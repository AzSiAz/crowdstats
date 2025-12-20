document.addEventListener('alpine:init', () => {
  Alpine.data('statsAutoRefresh', () => ({
    enabled: false,
    intervalId: null,
    intervalMs: 20000,
    toggle() {
      this.enabled = !this.enabled;
      if (this.enabled) {
        this.start();
      } else {
        this.stop();
      }
    },
    start() {
      if (this.intervalId) return;
      this.intervalId = setInterval(() => {
        if (this.$refs.statsForm) {
          this.$refs.statsForm.requestSubmit();
        }
      }, this.intervalMs);
    },
    stop() {
      if (this.intervalId) {
        clearInterval(this.intervalId);
        this.intervalId = null;
      }
    },
  }));
});
