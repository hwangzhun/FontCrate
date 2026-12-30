const gallery = document.querySelector('.gallery');
const shots = gallery.querySelectorAll('.shot');
const views = gallery.querySelector('.views');
const enlarge = gallery.querySelector('.enlarge');
const dialog = gallery.querySelector('dialog');
const preview = dialog.querySelector('img');

views.hidden = false;
Array.from(views.children).forEach((button, index) => {
  button.addEventListener('click', () => {
    shots.forEach((shot, i) => {
      shot.hidden = index !== i;
      views.children[i].setAttribute('aria-pressed', String(index === i));
    });
    enlarge.href = shots[index].href;
  });
});
gallery.querySelectorAll('a').forEach(link => {
  link.addEventListener('click', event => {
    if (!dialog.showModal || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    preview.src = link.href;
    preview.alt = gallery.querySelector('.shot:not([hidden]) img').alt;
    dialog.showModal();
    dialog.scrollTo(0, 0);
  });
});
dialog.addEventListener('click', event => {
  if (event.target === dialog) dialog.close();
});
