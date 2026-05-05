import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { open } from '@tauri-apps/plugin-shell'
import { writeText, readText } from '@tauri-apps/plugin-clipboard-manager'

const isTauri = typeof window !== 'undefined' && (
  '__TAURI__' in window || 
  '__TAURI_INTERNALS__' in window ||
  typeof (window as any).isTauri === 'function'
)
export const tauriAPI = {
  minimizeWindow: async () => {
    if (isTauri) {
      try {
        await invoke('minimize_window')
      } catch (e) {
        console.error('[Tauri] minimizeWindow error:', e)
      }
    }
  },
  
  maximizeWindow: async () => {
    if (isTauri) {
      try {
        await invoke('maximize_window')
      } catch (e) {
        console.error('[Tauri] maximizeWindow error:', e)
      }
    }
  },
  
  closeWindow: async () => {
    if (isTauri) {
      try {
        await invoke('close_window')
      } catch (e) {
        console.error('[Tauri] closeWindow error:', e)
      }
    }
  },
  
  expandWindow: async () => {
    if (isTauri) {
      try {
        await invoke('expand_window')
      } catch (e) {
        console.error('[Tauri] expandWindow error:', e)
      }
    }
  },
  
  shrinkWindow: async () => {
    if (isTauri) {
      try {
        await invoke('shrink_window')
      } catch (e) {
        console.error('[Tauri] shrinkWindow error:', e)
      }
    }
  },
  
  resizeSearchWindow: async (height: number) => {
    if (isTauri) {
      try {
        await invoke('resize_search_window', { height })
      } catch (e) {
        console.error('[Tauri] resizeSearchWindow error:', e)
      }
    }
  },
  
  openExternal: async (url: string) => {
    if (isTauri) {
      try {
        await open(url)
      } catch (e) {
        console.error('[Tauri] openExternal error:', e)
        window.open(url, '_blank')
      }
    } else {
      window.open(url, '_blank')
    }
  },
  
  openFolder: async (folderPath: string) => {
    if (isTauri) {
      try {
        await invoke('open_folder', { folderPath })
      } catch (e) {
        console.error('[Tauri] openFolder error:', e)
      }
    }
  },
  
  openApp: async (appPath: string) => {
    if (isTauri) {
      try {
        await invoke('open_app', { appPath })
      } catch (e) {
        console.error('[Tauri] openApp error:', e)
      }
    }
  },
  
  selectFile: async (): Promise<string | null> => {
    if (isTauri) {
      try {
        return await invoke('select_file')
      } catch (e) {
        console.error('[Tauri] selectFile error:', e)
        return null
      }
    }
    return null
  },
  
  autoImportApps: async () => {
    if (isTauri) {
      try {
        const result = await invoke('auto_import_apps')
        return result
      } catch (e) {
        return []
      }
    }
    return []
  },
  
  getAppIcons: async (apps: any[]) => {
    if (isTauri) {
      try {
        return await invoke('get_app_icons', { apps })
      } catch (e) {
        console.error('[Tauri] getAppIcons error:', e)
        return {}
      }
    }
    return {}
  },
  
  getExeIcon: async (exePath: string): Promise<string | null> => {
    if (isTauri) {
      try {
        return await invoke('get_exe_icon', { exePath })
      } catch (e) {
        console.error('[Tauri] getExeIcon error:', e)
        return null
      }
    }
    return null
  },
  
  setGlobalShortcut: async (accelerator: string): Promise<boolean> => {
    if (isTauri) {
      try {
        return await invoke('set_global_shortcut', { accelerator })
      } catch (e) {
        console.error('[Tauri] setGlobalShortcut error:', e)
        return false
      }
    }
    return false
  },
  
  getGlobalShortcut: async (): Promise<string> => {
    if (isTauri) {
      try {
        return await invoke('get_global_shortcut')
      } catch (e) {
        console.error('[Tauri] getGlobalShortcut error:', e)
        return 'Ctrl+Shift+Space'
      }
    }
    return 'Ctrl+Shift+Space'
  },
  
  setAutoLaunch: async (enable: boolean): Promise<boolean> => {
    if (isTauri) {
      try {
        return await invoke('set_auto_launch', { enable })
      } catch (e) {
        console.error('[Tauri] setAutoLaunch error:', e)
        return false
      }
    }
    return false
  },
  
  getAutoLaunch: async (): Promise<boolean> => {
    if (isTauri) {
      try {
        return await invoke('get_auto_launch')
      } catch (e) {
        console.error('[Tauri] getAutoLaunch error:', e)
        return false
      }
    }
    return false
  },
  
  importBrowserBookmarks: async () => {
    if (isTauri) {
      try {
        return await invoke('import_browser_bookmarks')
      } catch (e) {
        console.error('[Tauri] importBrowserBookmarks error:', e)
        return null
      }
    }
    return null
  },
  
  getBrowserBookmarksPath: async () => {
    if (isTauri) {
      try {
        const result = await invoke('get_browser_bookmarks_path')
        return result
      } catch (e) {
        console.error('[Tauri] getBrowserBookmarksPath error:', e)
        return []
      }
    }
    return []
  },
  
  autoReadBrowserBookmarks: async (browser: string) => {
    if (isTauri) {
      try {
        return await invoke('auto_read_browser_bookmarks', { browser })
      } catch (e) {
        console.error('[Tauri] autoReadBrowserBookmarks error:', e)
        return null
      }
    }
    return null
  },
  
  isWindowExpanded: async (): Promise<boolean> => {
    if (isTauri) {
      try {
        return await invoke('is_window_expanded')
      } catch (e) {
        console.error('[Tauri] isWindowExpanded error:', e)
        return false
      }
    }
    return false
  },
  
  getAppVersion: async (): Promise<string> => {
    if (isTauri) {
      try {
        return await invoke('get_app_version')
      } catch (e) {
        console.error('[Tauri] getAppVersion error:', e)
        return '1.0.0'
      }
    }
    return '1.0.0'
  },
  
  copyToClipboard: async (text: string): Promise<boolean> => {
    if (isTauri) {
      try {
        await writeText(text)
        return true
      } catch (e) {
        console.error('[Tauri] copyToClipboard error:', e)
        return false
      }
    } else {
      try {
        await navigator.clipboard.writeText(text)
        return true
      } catch {
        return false
      }
    }
  },
  
  readFromClipboard: async (): Promise<string | null> => {
    if (isTauri) {
      try {
        return await readText()
      } catch (e) {
        console.error('[Tauri] readFromClipboard error:', e)
        return null
      }
    } else {
      try {
        return await navigator.clipboard.readText()
      } catch {
        return null
      }
    }
  },
  
  onWindowRestored: (callback: () => void) => {
    if (isTauri) {
      const unlisten = listen('window-restored', callback)
      return () => {
        unlisten.then(fn => fn())
      }
    }
    return () => {}
  }
}

if (typeof window !== 'undefined') {
  (window as any).tauriAPI = tauriAPI
}

export default tauriAPI
