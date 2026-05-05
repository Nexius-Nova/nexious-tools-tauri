<template>
  <div class="title-bar">
    <div class="title-left">
      <div class="logo">
        <svg
          width="24"
          height="24"
          viewBox="0 0 256 289"
          fill="none"
          xmlns="http://www.w3.org/2000/svg"
        >
          <path fill="#FFC131" d="M178.497 104.93c0 15.155-12.285 27.44-27.44 27.44c-15.153 0-27.438-12.285-27.438-27.44c0-15.153 12.285-27.438 27.439-27.438s27.439 12.285 27.439 27.439"/>
          <circle cx="104.911" cy="183.505" r="27.439" fill="#24C8DB" transform="rotate(180 104.91 183.505)"/>
          <path fill="#FFC131" d="M207.93 192.86a104.8 104.8 0 0 1-36.168 14.717a73.6 73.6 0 0 0 3.617-33.176c29.953-10.472 49.82-38.964 49.292-70.69c-.53-31.727-21.336-59.542-51.622-69.008c-30.286-9.467-63.23 1.546-81.733 27.324a122.2 122.2 0 0 0-40.16 11.723C64.86 29.536 105.956-.445 152.244.005s86.794 31.224 99.636 75.697s-5.026 92.103-43.95 117.157M52.404 92.832l25.693 3.118a73.6 73.6 0 0 1 3.243-14.593a104.8 104.8 0 0 0-28.936 11.475"/>
          <path fill="#24C8DB" d="M47.913 95.577a104.8 104.8 0 0 1 36.419-14.842a73.46 73.46 0 0 0-4.116 33.3c-29.847 10.619-49.549 39.148-48.906 70.822c.642 31.673 21.484 59.38 51.738 68.78s63.127-1.62 81.604-27.352a122.2 122.2 0 0 0 40.16-11.6c-13.736 44.169-54.812 74.1-101.064 73.645c-46.252-.453-86.733-31.184-99.602-75.612s4.92-92.037 43.768-117.141m155.528 100.026l-.5.25z"/>
        </svg>
      </div>
      <span class="title">Nexious Tools</span>
    </div>
    <div class="title-center">
      <div class="search-hint">
        <template v-if="showBackButton">
          <kbd>Esc</kbd> 返回搜索 <span class="hint-divider">|</span>
        </template>
        <kbd>Ctrl</kbd> + <kbd>K</kbd> 页面搜索 <span class="hint-divider">|</span> <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>?</kbd> 帮助
      </div>
    </div>
    <div class="title-right">
      <button v-if="showBackButton" class="title-btn back-btn" @click="$emit('back')" title="返回快速搜索(Esc)">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <polyline points="4 14 10 14 10 20"></polyline>
          <polyline points="20 10 14 10 14 4"></polyline>
          <line x1="14" y1="10" x2="21" y2="3"></line>
          <line x1="3" y1="21" x2="10" y2="14"></line>
        </svg>
      </button>
      <button class="title-btn minimize" @click="minimize">
        <svg width="12" height="12" viewBox="0 0 12 12" fill="currentColor">
          <rect y="5" width="12" height="2" rx="1" />
        </svg>
      </button>
      <button class="title-btn maximize" @click="maximize">
        <svg
          width="12"
          height="12"
          viewBox="0 0 12 12"
          fill="none"
          stroke="currentColor"
          stroke-width="1.5"
        >
          <rect x="1" y="1" width="10" height="10" rx="1" />
        </svg>
      </button>
      <button class="title-btn close" @click="close">
        <svg width="12" height="12" viewBox="0 0 12 12" fill="currentColor">
          <path
            d="M1 1L11 11M11 1L1 11"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
          />
        </svg>
      </button>
    </div>
  </div>
</template>

<script setup>
defineProps({
  showBackButton: {
    type: Boolean,
    default: false
  }
})

defineEmits(['back'])

const minimize = () => {
  window.tauriAPI?.minimizeWindow();
};

const maximize = () => {
  window.tauriAPI?.maximizeWindow();
};

const close = () => {
  window.tauriAPI?.closeWindow();
};
</script>

<style scoped>
.title-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: var(--title-bar-height);
  padding: 0 12px;
  background: var(--card-bg);
  border-bottom: 1px solid var(--border-color);
  -webkit-app-region: drag;
}

.title-left {
  display: flex;
  align-items: center;
  gap: 10px;
}

.logo {
  display: flex;
  align-items: center;
  justify-content: center;
}

.title {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-primary);
}

.title-center {
  flex: 1;
  display: flex;
  justify-content: center;
}

.search-hint {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  color: var(--text-muted);
}

.search-hint kbd {
  padding: 2px 6px;
  background: var(--bg-color);
  border: 1px solid var(--border-color);
  border-radius: 4px;
  font-size: 11px;
  font-family: inherit;
  color: var(--text-secondary);
}

.hint-divider {
  margin: 0 8px;
  color: var(--border-color);
}

.title-right {
  display: flex;
  gap: 4px;
  -webkit-app-region: no-drag;
}

.title-btn {
  width: 36px;
  height: 28px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: transparent;
  border: none;
  border-radius: 4px;
  color: var(--text-secondary);
  cursor: pointer;
  transition: all 0.15s;
}

.title-btn:hover {
  background: var(--bg-color);
  color: var(--text-primary);
}

.title-btn.close:hover {
  background: #ff4d4f;
  color: white;
}

.back-btn:hover {
  background: var(--primary-light);
  color: var(--primary-color);
}

@media (max-width: 768px) {
  .search-hint {
    display: none;
  }
}
</style>
