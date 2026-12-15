addToLibrary({
  gizlet_web_active() {
    return globalThis.gizletInput?.active() ? 1 : 0;
  },
  gizlet_web_ready() {
    globalThis.riftwatchReady();
  },
});
