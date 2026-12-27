import '@testing-library/jest-dom';
import '@/i18n';
import { registerHooks } from 'node:module';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

// The icon package publishes extensionless ESM paths. Resolve those paths
// when Node loads the package through another dependency during tests.
const hooksKey = Symbol.for('rustudio.test.icon-esm-hooks');
const hookState = process as typeof process & { [hooksKey]?: boolean };
if (!hookState[hooksKey]) {
  registerHooks({
    resolve(specifier, context, nextResolve) {
      try {
        return nextResolve(specifier, context);
      } catch (error) {
        if (context.parentURL?.includes('/@lobehub/icons/') && specifier.startsWith('.')) {
          for (const suffix of ['/index.js', '.js']) {
            try {
              return nextResolve(specifier + suffix, context);
            } catch {
              // Try the next ESM filename.
            }
          }
        }
        throw error;
      }
    },
    load(url, context, nextLoad) {
      if (url.includes('/@lobehub/icons/') && url.endsWith('.json')) {
        return {
          format: 'module',
          source: `export default ${readFileSync(fileURLToPath(url), 'utf8')};`,
          shortCircuit: true,
        };
      }
      return nextLoad(url, context);
    },
  });
  hookState[hooksKey] = true;
}

// Node ≥22.4 registers unbacked `localStorage`/`sessionStorage` getters on
// globalThis that return undefined (with a warning) unless --localstorage-file
// is passed. Vitest's jsdom injection then drops jsdom's own storage objects —
// keys that already exist on globalThis are only kept when on vitest's
// allowlist, and the storage keys are not on it. Rebind both to a small
// in-memory Storage shim so stores using `persist` work again.
class MemoryStorage implements Storage {
  private data = new Map<string, string>();

  get length() {
    return this.data.size;
  }

  clear() {
    this.data.clear();
  }

  getItem(key: string) {
    return this.data.get(key) ?? null;
  }

  key(index: number) {
    return [...this.data.keys()][index] ?? null;
  }

  removeItem(key: string) {
    this.data.delete(key);
  }

  setItem(key: string, value: string) {
    this.data.set(key, String(value));
  }
}

if (typeof window !== 'undefined' && typeof localStorage === 'undefined') {
  for (const key of ['localStorage', 'sessionStorage'] as const) {
    Object.defineProperty(globalThis, key, {
      configurable: true,
      writable: true,
      value: new MemoryStorage(),
    });
  }
}

if (typeof window !== 'undefined' && !window.matchMedia) {
  Object.defineProperty(window, 'matchMedia', {
    writable: true,
    value: (query: string) => ({
      matches: false,
      media: query,
      onchange: null,
      addListener: () => {},
      removeListener: () => {},
      addEventListener: () => {},
      removeEventListener: () => {},
      dispatchEvent: () => false,
    }),
  });
}

if (typeof globalThis.ResizeObserver === 'undefined') {
  class ResizeObserver {
    observe() {}
    unobserve() {}
    disconnect() {}
  }

  globalThis.ResizeObserver = ResizeObserver;
}
