<template>
  <div
    class="quick-launch-mode"
    ref="quickLaunchRef"
    :class="{ 'dark-mode': isDarkMode }"
  >
    <div class="search-box" :class="{ 'dark-mode': isDarkMode }">
      <div class="search-logo" @dblclick.prevent.stop @mousedown="handleLogoMouseDown">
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
      <n-input
        ref="quickSearchInput"
        v-model:value="quickSearchQuery"
        placeholder="搜索网站、密码、代码片段、文档..."
        size="large"
        clearable
        @keydown="handleQuickSearchKeydown"
        @focus="handleSearchFocus"
        @blur="handleSearchBlur"
      >
        <template #suffix>
          <n-button
            text
            @mousedown.prevent
            @click="handleOpenSettings"
            class="settings-icon"
          >
            <template #icon>
              <n-icon size="18"><SettingsOutline /></n-icon>
            </template>
          </n-button>
        </template>
      </n-input>
    </div>

    <div
      class="command-list"
      v-if="isInputFocused && quickResults.length > 0"
      ref="resultsContainerRef"
    >
      <div
        v-for="(item, index) in quickResults"
        :key="item.type + '-' + item.id"
        :ref="el => resultItemRefs[index] = el"
        :class="['command-item', { selected: index === selectedResultIndex }]"
        @click="handleQuickResultSelect(item)"
        @mousedown.prevent
        @mouseenter="selectedResultIndex = index"
      >
        <div class="command-icon">
          <n-avatar
            v-if="item.type === 'website' || item.type === 'bookmark'"
            :src="item.favicon"
            :size="18"
            round
          />
          <n-avatar
            v-else-if="item.type === 'app'"
            :src="item.favicon"
            :size="18"
            round
          />
          <n-icon v-else-if="item.type === 'password'" size="18"><KeyOutline /></n-icon>
          <n-icon v-else-if="item.type === 'document'" size="18"><DocumentOutline /></n-icon>
          <n-icon v-else-if="item.type === 'local-folder'" size="18"><FolderOutline /></n-icon>
          <n-icon v-else-if="item.type === 'default-search'" size="18"><SearchOutline /></n-icon>
          <n-icon v-else-if="item.type === 'direct-url'" size="18"><GlobeOutline /></n-icon>
          <n-icon v-else size="18"><CodeSlashOutline /></n-icon>
        </div>
        <div class="command-content">
          <div class="command-name">{{ item.name }}</div>
          <div class="command-desc" v-if="item.subtitle">{{ item.subtitle }}</div>
        </div>
      </div>
    </div>

    <div class="command-empty" v-else-if="isInputFocused && quickSearchQuery && quickResults.length === 0">
      <n-text depth="3">未找到匹配的结果</n-text>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, watch, nextTick, onMounted } from "vue";
import { storeToRefs } from "pinia";
import {
  NInput,
  NButton,
  NIcon,
  NAvatar,
  NText
} from "naive-ui";
import {
  SearchOutline,
  SettingsOutline,
  KeyOutline,
  CodeSlashOutline,
  EnterOutline,
  DocumentOutline,
  GlobeOutline,
  FolderOutline
} from "@vicons/ionicons5";
import { useDataStore } from "../store/data";

const emit = defineEmits(["openSettings", "navigateTo", "updateSize", "clearSearch"]);

const props = defineProps({
  isDarkMode: {
    type: Boolean,
    default: false
  }
});

const dataStore = useDataStore();
const { websites, passwords, snippets, documents } = storeToRefs(dataStore);

const quickSearchInput = ref(null);
const quickSearchQuery = ref("");
const selectedResultIndex = ref(0);
const quickLaunchRef = ref(null);
const isInputFocused = ref(false);
const resultsContainerRef = ref(null);
const resultItemRefs = ref([]);
let resizeTimeout = null;

const truncateUrl = (url, maxLength = 40) => {
  if (!url) return '';
  try {
    const urlObj = new URL(url);
    const display = urlObj.hostname + urlObj.pathname;
    if (display.length <= maxLength) return display;
    return display.substring(0, maxLength) + '...';
  } catch {
    if (url.length <= maxLength) return url;
    return url.substring(0, maxLength) + '...';
  }
};

const isValidUrl = (str) => {
  try {
    if (str.startsWith('http://') || str.startsWith('https://')) {
      new URL(str);
      return true;
    }
    const urlWithProtocol = 'https://' + str;
    const url = new URL(urlWithProtocol);
    const hostname = url.hostname;
    if (hostname.includes('.') && hostname.split('.').pop().length >= 2) {
      return true;
    }
    return false;
  } catch {
    return false;
  }
};

const isValidLocalPath = (str) => {
  if (!str || typeof str !== 'string') return false;
  const trimmed = str.trim();
  const windowsPathRegex = /^[a-zA-Z]:[/\\].+/;
  if (!windowsPathRegex.test(trimmed)) return false;
  const normalizedPath = trimmed.replace(/\//g, '\\');
  return normalizedPath;
};

const normalizeUrl = (str) => {
  if (str.startsWith('http://') || str.startsWith('https://')) {
    return str;
  }
  return 'https://' + str;
};

const quickResults = computed(() => {
  const results = [];
  const query = quickSearchQuery.value.trim();

  if (!query) {
    const sortedWebsites = [...websites.value]
      .sort((a, b) => {
        return new Date(b.created_at || 0) - new Date(a.created_at || 0);
      });

    results.push(
      ...sortedWebsites.slice(0, 8).map((w) => ({
        ...w,
        type: w.type === "app" ? "app" : (w.type === "bookmark" ? "bookmark" : "website"),
        typeLabel: w.type === "app" ? "应用" : (w.type === "bookmark" ? "书签" : "网站"),
        name: w.name,
        subtitle: w.type === "app" ? "本地应用" : (w.type === "bookmark" ? truncateUrl(w.url) : (w.alias || truncateUrl(w.url)))
      }))
    );
    return results.slice(0, 8);
  }

  const spaceIndex = query.indexOf(' ');
  if (spaceIndex > 0) {
    const prefix = query.substring(0, spaceIndex).toLowerCase();
    const searchTerm = query.substring(spaceIndex + 1);
    
    const matchedWebsites = websites.value.filter(w => 
      w.type !== 'app' && 
      w.search_url && 
      (w.name?.toLowerCase().includes(prefix) || w.alias?.toLowerCase().includes(prefix))
    );
    
    if (matchedWebsites.length > 0 && searchTerm) {
      const firstMatch = matchedWebsites[0]
      return [{
        ...firstMatch,
        type: 'website',
        typeLabel: '搜索',
        name: `${firstMatch.name} 搜索: ${searchTerm}`,
        subtitle: `在 ${firstMatch.name} 中搜索`,
        isSearch: true,
        searchTerm: searchTerm
      }];
    }
  }

  websites.value.forEach((w) => {
    const searchPrefix = spaceIndex > 0 ? query.substring(0, spaceIndex).toLowerCase() : query
    if (
      w.name?.toLowerCase().includes(searchPrefix) ||
      w.alias?.toLowerCase().includes(searchPrefix)
    ) {
      results.push({
        ...w,
        type: w.type === "app" ? "app" : "website",
        typeLabel: w.type === "app" ? "应用" : "网站",
        name: w.name,
        subtitle: w.type === "app" ? "本地应用" : (w.alias || truncateUrl(w.url))
      });
    }
  });

  passwords.value.forEach((p) => {
    const name = p.title || p.website_name || p.username;
    const searchPrefix = spaceIndex > 0 ? query.substring(0, spaceIndex).toLowerCase() : query
    if (
      name?.toLowerCase().includes(searchPrefix) ||
      p.username?.toLowerCase().includes(searchPrefix) ||
      p.website_url?.toLowerCase().includes(searchPrefix)
    ) {
      results.push({
        ...p,
        type: "password",
        typeLabel: "密码",
        name: name,
        subtitle: p.username
      });
    }
  });

  snippets.value.forEach((s) => {
    const searchPrefix = spaceIndex > 0 ? query.substring(0, spaceIndex).toLowerCase() : query
    if (
      s.title?.toLowerCase().includes(searchPrefix)
    ) {
      results.push({
        ...s,
        type: "snippet",
        typeLabel: "代码",
        name: s.title,
        subtitle: s.language
      });
    }
  });

  documents.value.forEach((d) => {
    const searchPrefix = spaceIndex > 0 ? query.substring(0, spaceIndex).toLowerCase() : query
    if (
      d.title?.toLowerCase().includes(searchPrefix)
    ) {
      results.push({
        ...d,
        type: "document",
        typeLabel: "文档",
        name: d.title,
        subtitle: d.source_url || '文档'
      });
    }
  });

  if (results.length === 0 && query) {
    const localPath = isValidLocalPath(query);
    if (localPath) {
      results.push({
        id: 'local-folder',
        type: 'local-folder',
        typeLabel: '文件夹',
        name: `打开文件夹: ${localPath}`,
        subtitle: localPath,
        path: localPath
      });
    } else if (isValidUrl(query)) {
      results.push({
        id: 'direct-url',
        type: 'direct-url',
        typeLabel: '访问',
        name: `访问: ${query}`,
        subtitle: normalizeUrl(query),
        url: normalizeUrl(query)
      });
    } else {
      results.push({
        id: 'default-search',
        type: 'default-search',
        typeLabel: '搜索',
        name: `在浏览器中搜索: ${query}`,
        subtitle: '必应搜索',
        searchTerm: query
      });
    }
  }

  return results.slice(0, 8);
});

const updateWindowSize = async () => {
  if (resizeTimeout) {
    clearTimeout(resizeTimeout);
  }
  
  resizeTimeout = setTimeout(async () => {
    resizeTimeout = null;
    
    const isExpanded = await window.tauriAPI?.isWindowExpanded();
    if (isExpanded) {
      return;
    }
    
    if (quickLaunchRef.value) {
      await nextTick();
      const rect = quickLaunchRef.value.getBoundingClientRect();
      const height = Math.round(rect.height);
      emit("updateSize", height);
      window.tauriAPI?.resizeSearchWindow(height);
    }
  }, 100);
};

const handleQuickResultSelect = (item) => {
  quickSearchQuery.value = '';
  if (item.type === 'local-folder' && item.path) {
    window.tauriAPI?.openFolder(item.path);
  } else if (item.type === 'direct-url' && item.url) {
    window.tauriAPI?.openExternal(item.url);
  } else if (item.type === 'default-search' && item.searchTerm) {
    const searchUrl = `https://www.bing.com/search?q=${encodeURIComponent(item.searchTerm)}`;
    window.tauriAPI?.openExternal(searchUrl);
  } else if (item.isSearch && item.search_url && item.searchTerm) {
    const searchUrl = item.search_url.replace('{query}', encodeURIComponent(item.searchTerm));
    window.tauriAPI?.openExternal(searchUrl);
  } else if (item.type === "website" && item.url) {
    window.tauriAPI?.openExternal(item.url);
  } else if (item.type === "app" && item.app_path) {
    window.tauriAPI?.openApp(item.app_path);
  } else if (item.type === "password") {
    emit("navigateTo", { type: "password", id: item.id });
  } else if (item.type === "snippet") {
    emit("navigateTo", { type: "snippet", id: item.id });
  } else if (item.type === "document") {
    emit("navigateTo", { type: "document", id: item.id });
  }
};

const handleQuickSearchKeydown = (e) => {
  if (e.key === "ArrowDown") {
    e.preventDefault();
    if (selectedResultIndex.value < quickResults.value.length - 1) {
      selectedResultIndex.value++;
    }
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    if (selectedResultIndex.value > 0) {
      selectedResultIndex.value--;
    }
  } else if (e.key === "Enter") {
    e.preventDefault();
    if (quickResults.value.length > 0) {
      handleQuickResultSelect(quickResults.value[selectedResultIndex.value]);
    }
  }
};

const handleSearchFocus = () => {
  isInputFocused.value = true;
  nextTick(updateWindowSize);
};

const handleSearchBlur = () => {
  setTimeout(() => {
    isInputFocused.value = false;
  }, 150);
};

const handleLogoMouseDown = () => {
  quickSearchInput.value?.blur();
};

const handleOpenSettings = () => {
  emit("openSettings");
};

const scrollToSelectedResult = () => {
  nextTick(() => {
    const selectedItem = resultItemRefs.value[selectedResultIndex.value];
    if (selectedItem && resultsContainerRef.value) {
      selectedItem.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
    }
  });
};

const focusInput = () => {
  quickSearchInput.value?.focus();
};

const selectInput = () => {
  quickSearchInput.value?.select();
};

const clearSearch = () => {
  quickSearchQuery.value = "";
  isInputFocused.value = false;
  nextTick(updateWindowSize);
};

watch(quickSearchQuery, () => {
  selectedResultIndex.value = 0;
  resultItemRefs.value = [];
  if (isInputFocused.value) {
    nextTick(updateWindowSize);
  }
});

watch(selectedResultIndex, () => {
  scrollToSelectedResult();
});

watch(quickResults, () => {
  updateWindowSize();
});

watch(isInputFocused, () => {
  updateWindowSize();
});

onMounted(() => {
  nextTick(() => {
    quickSearchInput.value?.focus();
    updateWindowSize();
  });
});

defineExpose({
  focusInput,
  selectInput,
  clearSearch,
  updateWindowSize
});
</script>

<style scoped>
.quick-launch-mode {
  display: flex;
  flex-direction: column;
  /* padding: 6px; */
  border-radius: 10px;
}

.quick-launch-mode.dark-mode {
  background: transparent;
}

.search-box {
  background: rgba(255, 255, 255, 0.98);
  border-top-left-radius: 10px;
  border-top-right-radius: 10px;
  padding: 8px;
  -webkit-app-region: no-drag;
  transition: background 0.3s, box-shadow 0.3s;
  display: flex;
  align-items: center;
}

.search-box.dark-mode {
  background: rgba(30, 30, 30, 0.98);
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.4);
}

.search-logo {
  display: flex;
  align-items: center;
  justify-content: center;
  margin-right: 8px;
  flex-shrink: 0;
  -webkit-app-region: drag;
  -webkit-user-select: none;
}

.search-box :deep(.n-input) {
  --n-height: 48px;
  --n-font-size: 15px;
  flex: 1;
}

.search-box.dark-mode :deep(.n-input) {
  --n-color: transparent;
  --n-text-color: #ffffff;
  --n-placeholder-color: rgba(255, 255, 255, 0.5);
}

.search-box :deep(.n-input .n-input__border),
.search-box :deep(.n-input .n-input__state-border) {
  border: none;
  box-shadow: none;
}

.settings-icon {
  padding: 8px;
  cursor: pointer;
  border-radius: 8px;
  color: var(--text-muted);
  transition: all 0.2s;
}

.settings-icon:hover {
  background: rgba(0, 0, 0, 0.05);
  color: var(--text-primary);
}

.search-box.dark-mode .settings-icon:hover {
  background: rgba(255, 255, 255, 0.1);
}

.command-list {
  max-height: 320px;
  overflow-y: auto;
  padding: 8px;
  background: rgba(255, 255, 255, 0.98);
  border-bottom-left-radius: 10px;
  border-bottom-right-radius: 10px;
}

.command-item {
  display: flex;
  align-items: center;
  padding: 10px 12px;
  border-radius: 8px;
  cursor: pointer;
  transition: background 0.15s;
}

.command-item:hover,
.command-item.selected {
  background: var(--primary-light);
}

.command-icon {
  width: 32px;
  height: 32px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 8px;
  background: var(--bg-color);
  margin-right: 12px;
  color: var(--primary-color);
}

.command-content {
  flex: 1;
  min-width: 0;
}

.command-name {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-color);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.command-desc {
  font-size: 12px;
  color: var(--text-color-3);
  margin-top: 2px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.command-empty {
  padding: 32px;
  text-align: center;
  background: rgba(255, 255, 255, 0.98);
  border-bottom-left-radius: 10px;
  border-bottom-right-radius: 10px;
}

@media (max-width: 768px) {
  .search-box :deep(.n-input) {
    --n-height: 40px;
    --n-font-size: 14px;
  }
  
  .command-item {
    padding: 8px 12px;
  }
  
  .command-icon {
    width: 28px;
    height: 28px;
    margin-right: 10px;
  }
}
</style>
