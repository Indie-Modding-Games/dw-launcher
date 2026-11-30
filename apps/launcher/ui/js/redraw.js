let draw = () => {};

export function setRedraw(renderAll) {
  draw = renderAll;
}

export function redraw() {
  draw();
}
