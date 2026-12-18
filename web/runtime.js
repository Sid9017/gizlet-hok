addToLibrary({
  moonford_hero__deps: ['$UTF8ToString'],
  moonford_hero(id, info) {
    globalThis.moonfordRoster?.(id, UTF8ToString(info).split('|'));
  },
  gizlet_web_active() {
    return globalThis.gizletInput?.active() ? 1 : 0;
  },
  gizlet_web_ready() {
    globalThis.riftwatchReady();
  },
});
