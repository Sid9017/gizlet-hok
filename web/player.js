const canvas = document.querySelector('#canvas');
const statusText = document.querySelector('#status');
var Module = {
  canvas,
  onAbort(reason) {
    statusText.hidden = false;
    statusText.textContent = `Riftwatch could not start: ${reason}`;
  },
};

window.riftwatchReady = () => {
  statusText.hidden = true;
  window.riftwatchBooted = true;
  const viewport = window.gizletViewport;
  if (viewport) Module._riftwatch_resize(viewport.pixelWidth, viewport.pixelHeight);
  if (!window.gizletInput.hosted) canvas.focus({ preventScroll: true });
};

window.addEventListener('gizlet:resize', () => {
  const viewport = window.gizletViewport;
  if (window.riftwatchBooted && viewport) {
    Module._riftwatch_resize(viewport.pixelWidth, viewport.pixelHeight);
  }
});
