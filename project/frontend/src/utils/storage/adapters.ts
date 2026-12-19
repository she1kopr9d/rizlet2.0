import type { CacheAdapter } from './base';

export const localStorageAdapter: CacheAdapter = {
    getItem: (k) => window.localStorage.getItem(k),
    setItem: (k, v) => window.localStorage.setItem(k, v),
    removeItem: (k) => window.localStorage.removeItem(k),
    keys: () => Object.keys(window.localStorage),
};

export const sessionStorageAdapter: CacheAdapter = {
    getItem: (k) => window.sessionStorage.getItem(k),
    setItem: (k, v) => window.sessionStorage.setItem(k, v),
    removeItem: (k) => window.sessionStorage.removeItem(k),
    keys: () => Object.keys(window.sessionStorage),
};

export function createMemoryAdapter(): CacheAdapter {
    const map = new Map<string, string>();
    return {
        getItem: (k) => map.get(k) ?? null,
        setItem: (k, v) => void map.set(k, v),
        removeItem: (k) => void map.delete(k),
        keys: () => Array.from(map.keys()),
    };
}