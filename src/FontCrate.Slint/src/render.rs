use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::sync::Arc;

struct Glyph {
    index: u16,
    x: f32,
    y: f32,
}
pub fn render(
    bytes: Arc<Vec<u8>>,
    index: u32,
    text: &str,
    size: i32,
    width: i32,
    paper: i32,
    lines: usize,
) -> Result<Value> {
    let w = width.clamp(64, 1600) as usize;
    let em = size.clamp(8, 192) as f32;
    let font = rustybuzz::Face::from_slice(&bytes, index).context("无法读取字体")?;
    let scale = em / font.units_per_em() as f32;
    let step = em * 1.35;
    let mut y = em + 6.;
    let mut glyphs = vec![];
    let mut n = 0;
    let mut missing = 0;
    'lines: for line in text.lines() {
        let mut input = rustybuzz::UnicodeBuffer::new();
        input.push_str(line);
        input.guess_segment_properties();
        let run = rustybuzz::shape(&font, &[], input);
        let mut x = if w == 64 {
            ((64.0
                - run
                    .glyph_positions()
                    .iter()
                    .map(|p| p.x_advance as f32 * scale)
                    .sum::<f32>())
                / 2.)
                .max(0.)
        } else {
            10.
        };
        for (g, p) in run.glyph_infos().iter().zip(run.glyph_positions()) {
            let dx = p.x_advance as f32 * scale;
            if x + dx > w as f32 - 8. && x > 10. {
                n += 1;
                if n >= lines {
                    break 'lines;
                }
                x = 10.;
                y += step;
            }
            if g.glyph_id == 0 {
                missing += 1
            }
            glyphs.push(Glyph {
                index: g.glyph_id as u16,
                x: x + p.x_offset as f32 * scale,
                y: y - p.y_offset as f32 * scale,
            });
            x += dx;
        }
        n += 1;
        if n >= lines {
            break;
        }
        y += step;
    }
    let h = ((glyphs.last().map_or(em + 6., |g| g.y) + em * 0.35 + 6.) as usize).clamp(20, 3000);
    let (bg, fg): ([u8; 3], [u8; 3]) = match paper {
        1 => ([248, 241, 223], [57, 46, 34]),
        2 => ([228, 232, 237], [32, 38, 49]),
        4 => ([35, 40, 50], [238, 242, 255]),
        3 => ([25, 27, 33], [244, 245, 247]),
        _ => ([255, 255, 255], [22, 26, 32]),
    };
    let mut pixels = [bg[2], bg[1], bg[0], 255].repeat(w * h);
    let mut put = |x: i32, y: i32, a: u8| {
        if x < 0 || y < 0 || x as usize >= w || y as usize >= h {
            return;
        }
        let i = (y as usize * w + x as usize) * 4;
        for k in 0..3 {
            pixels[i + k] = ((pixels[i + k] as u16 * (255 - a as u16)
                + fg[2 - k] as u16 * a as u16)
                / 255) as u8
        }
    };
    #[cfg(windows)]
    {
        use winapi::um::{dcommon::DWRITE_MEASURING_MODE_NATURAL, dwrite::*};
        let file =
            dwrote::FontFile::new_from_buffer(bytes.clone()).context("DirectWrite 无法加载字体")?;
        let face = file
            .create_face(index, 0)
            .map_err(|e| anyhow::anyhow!("DirectWrite {e:x}"))?;
        for g in glyphs {
            let run = DWRITE_GLYPH_RUN {
                fontFace: unsafe { face.as_ptr() },
                fontEmSize: em,
                glyphCount: 1,
                glyphIndices: &g.index,
                glyphAdvances: std::ptr::null(),
                glyphOffsets: std::ptr::null(),
                isSideways: 0,
                bidiLevel: 0,
            };
            let a = dwrote::GlyphRunAnalysis::create(
                &run,
                1.,
                None,
                DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC,
                DWRITE_MEASURING_MODE_NATURAL,
                g.x,
                g.y,
            )
            .map_err(|_| anyhow::anyhow!("字形分析失败"))?;
            let kind = DWRITE_TEXTURE_CLEARTYPE_3x1;
            let r = a
                .get_alpha_texture_bounds(kind)
                .map_err(|_| anyhow::anyhow!("无法取得字形边界"))?;
            let (dx, dy) = (
                r.right as i64 - r.left as i64,
                r.bottom as i64 - r.top as i64,
            );
            if dx <= 0 || dy <= 0 {
                continue;
            }
            ensure!(dx <= 4096 && dy <= 4096, "字形过大");
            let buf = a
                .create_alpha_texture(kind, r)
                .map_err(|_| anyhow::anyhow!("字形渲染失败"))?;
            for (i, p) in buf.chunks_exact(3).enumerate() {
                put(
                    r.left + i as i32 % dx as i32,
                    r.top + i as i32 / dx as i32,
                    ((p[0] as u16 + p[1] as u16 + p[2] as u16) / 3) as u8,
                )
            }
        }
    }
    #[cfg(not(windows))]
    {
        let f = fontdue::Font::from_bytes(
            bytes.as_slice(),
            fontdue::FontSettings {
                collection_index: index,
                ..Default::default()
            },
        )
        .map_err(anyhow::Error::msg)?;
        for g in glyphs {
            ensure!(g.index < f.glyph_count(), "字形索引超出范围");
            let (m, data) = f.rasterize_indexed(g.index, em);
            for (i, a) in data.into_iter().enumerate() {
                put(
                    g.x as i32 + m.xmin + (i % m.width) as i32,
                    g.y as i32 - m.ymin - m.height as i32 + (i / m.width) as i32,
                    a,
                )
            }
        }
    }
    Ok(json!({"w":w,"h":h,"data":STANDARD.encode(pixels),"missing":missing}))
}
