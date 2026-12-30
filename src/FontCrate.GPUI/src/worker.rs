use super::*;
use std::sync::{Mutex, OnceLock, atomic::Ordering, mpsc};
pub type Picture = Arc<RenderImage>;
pub enum Event {
    Page(u64, bool, Value),
    Message(String),
    Meter(usize, usize),
    Ask(String, String, mpsc::Sender<bool>),
    Thumb(String, Option<Picture>),
    Closed,
    Failed(String),
}
static OUT: OnceLock<async_channel::Sender<Event>> = OnceLock::new();
fn emit(e: Event) {
    if let Some(out) = OUT.get() {
        let _ = out.try_send(e);
    }
}
pub fn meter(done: usize, total: usize) {
    emit(Event::Meter(done, total))
}
pub fn progress(text: String) {
    emit(Event::Message(text))
}
pub fn confirm(title: &str, body: &str) -> anyhow::Result<()> {
    let (tx, rx) = mpsc::channel();
    emit(Event::Ask(title.into(), body.into(), tx));
    anyhow::ensure!(rx.recv() == Ok(true), "已取消");
    Ok(())
}
pub fn picture(v: &Value) -> Option<Picture> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let bytes = STANDARD.decode(v["data"].as_str()?).ok()?;
    let image =
        image::RgbaImage::from_raw(v["w"].as_u64()? as u32, v["h"].as_u64()? as u32, bytes)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(image)])))
}
#[derive(Clone)]
pub struct Job {
    pub key: String,
    pub id: String,
    pub text: String,
    pub size: i32,
    pub width: i32,
    pub paper: i32,
}
#[derive(Clone)]
pub struct Worker {
    tx: mpsc::Sender<Value>,
    visible: Arc<Mutex<Vec<Job>>>,
    latest: Arc<std::sync::atomic::AtomicU64>,
}
impl Worker {
    pub fn send(&self, v: Value) {
        if let Some(serial) = v["serial"].as_u64() {
            self.latest.store(serial, Ordering::Release);
        }
        if self.tx.send(v).is_err() {
            emit(Event::Failed("后台服务已停止，请重启".into()));
        }
    }
    pub fn thumbnails(&self, jobs: Vec<Job>) {
        let mut q = self.visible.lock().unwrap();
        let wake = q.is_empty() && !jobs.is_empty();
        *q = jobs;
        if wake {
            self.send(Value::Null)
        }
    }
    pub fn start() -> (Self, async_channel::Receiver<Event>) {
        let (tx, rx) = mpsc::channel::<Value>();
        let (out, events) = async_channel::unbounded();
        let _ = OUT.set(out);
        let worker = Self {
            tx,
            visible: Default::default(),
            latest: Default::default(),
        };
        let latest = worker.latest.clone();
        let visible = worker.visible.clone();
        std::thread::spawn(move || {
            let mut lib = match library::data_dir().and_then(library::Library::new) {
                Ok(v) => v,
                Err(e) => {
                    emit(Event::Failed(format!("无法打开字体库 · {e}")));
                    return;
                }
            };
            loop {
                let request = match rx.try_recv() {
                    Ok(v) => v,
                    Err(mpsc::TryRecvError::Disconnected) => break,
                    Err(_) => {
                        let job = visible.lock().unwrap().pop();
                        if let Some(job) = job {
                            let image =
                                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                    lib.thumbnail(
                                        &job.id, &job.text, job.size, job.width, job.paper,
                                    )
                                    .ok()
                                    .and_then(|v| picture(&v))
                                }))
                                .unwrap_or(None);
                            emit(Event::Thumb(job.key, image));
                            continue;
                        }
                        match rx.recv() {
                            Ok(v) => v,
                            Err(_) => break,
                        }
                    }
                };
                if request.is_null() {
                    continue;
                }
                if request["cmd"] == "shutdown" {
                    db::CANCEL.store(false, Ordering::Relaxed);
                    match lib.shutdown() {
                        Ok(()) => {
                            emit(Event::Closed);
                            return;
                        }
                        Err(e) => emit(Event::Failed(format!(
                            "停用失败，请关闭占用字体的应用后重试 · {e}"
                        ))),
                    }
                    continue;
                }
                let serial = request["serial"].as_u64().unwrap_or_default();
                let action = request["cmd"] != "page";
                // Skip obsolete read requests, but never drop a mutation.
                if !action && serial < latest.load(Ordering::Acquire) {
                    continue;
                }
                let result =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| lib.handle(&request)))
                        .unwrap_or_else(|_| Err(anyhow::anyhow!("后台任务异常")))
                        .unwrap_or_else(|e| json!({"error":e.to_string()}));
                emit(Event::Page(serial, action, result));
            }
            db::CANCEL.store(false, Ordering::Relaxed);
            let _ = lib.shutdown();
        });
        (worker, events)
    }
}

#[cfg(test)]
mod tests {
    use super::{Job, Worker, json, mpsc, picture};
    #[test]
    fn accepts_only_complete_bgra_images() {
        assert!(picture(&json!({"w":1,"h":1,"data":"/////w=="})).is_some());
        assert!(picture(&json!({"w":2,"h":1,"data":"/////w=="})).is_none());
        assert!(picture(&json!({"w":1,"h":1,"data":"!"})).is_none());
    }
    #[test]
    fn scrolling_replaces_queued_thumbnails() {
        let (tx, rx) = mpsc::channel();
        let worker = Worker {
            tx,
            visible: Default::default(),
            latest: Default::default(),
        };
        for id in ["first", "last"] {
            worker.thumbnails(vec![Job {
                id: id.into(),
                key: id.into(),
                text: "Aa".into(),
                size: 32,
                width: 220,
                paper: 0,
            }]);
        }
        assert_eq!(worker.visible.lock().unwrap()[0].id, "last");
        assert_eq!(rx.try_iter().count(), 1);
    }
}
