// Talks to the Tauri backend. Outside Tauri (tests, screenshots, `npm run
// dev`), a mock backend fed by `window.__MAGPIE_RUST_MOCK__` stands in.

function tauriInvoke() {
  return globalThis.__TAURI__?.core?.invoke;
}

export function createBridge(mock = globalThis.__MAGPIE_RUST_MOCK__) {
  const invoke = tauriInvoke();
  if (invoke) return { invoke: (cmd, args) => invoke(cmd, args), mock: false };
  const state = structuredClone(mock ?? { setup: null, running: false, status: null });
  const handlers = {
    load_setup: () => state.setup,
    save_setup: ({ setup }) => {
      state.setup = { ...setup, configDir: "~/.config/magpie-rust", configured: true };
      return { path: "~/.config/magpie-rust/magpie-rust.env" };
    },
    wiring: ({ action, client }) => {
      state.clients ??= {};
      if (action === "connect" || action === "disconnect") state.clients[client] = action === "connect";
      const doc = state.doctor ?? {};
      return {
        clients: state.clients,
        port_available: doc.port_available ?? !state.running,
        gateway_running: doc.gateway_running ?? Boolean(state.running),
        registry_error: doc.registry_error ?? null,
        upstreams: doc.upstreams ?? state.status?.upstreams ?? [],
      };
    },
    save_settings: ({ settings, routes }) => {
      state.setup.routes = routes;
      state.setup.upstream = routes.upstream;
      state.setup = { ...state.setup, settings };
      return null;
    },
    gateway_state: () => ({ running: state.running, address: state.running ? state.setup?.listen : null, error: null }),
    start_gateway: () => {
      state.running = true;
      return { running: true, address: state.setup?.listen, error: null };
    },
    stop_gateway: () => {
      state.running = false;
      return { running: false, address: null, error: null };
    },
    gateway_status: () => (state.running ? state.status : null),
    gateway_quota: ({ window = "all", format = "json" } = {}) => {
      if (!state.running || !state.status) return null;
      if (format === "csv") return state.quotaCsv ?? null;
      return JSON.stringify({ window, ...(state.status.usage_ledger ?? {}) });
    },
    check_update: ({ manual = false } = {}) => {
      if (state.update) {
        const u = structuredClone(state.update);
        if (!manual && !u.auto_check) return { ...u, status: "disabled", cached: true };
        return { ...u, cached: !manual };
      }
      return {
        current_version: state.setup?.appVersion || state.status?.version || "0.12.6",
        latest_version: state.setup?.appVersion || state.status?.version || "0.12.6",
        update_available: false,
        status: "up_to_date",
        cached: !manual,
        auto_check: true,
        skipped_version: null,
        dismissed_version: null,
        release_url: "https://github.com/wnzai/magpie-rust/releases/latest",
        install_method: "desktop-macos",
        upgrade_command: "curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh -s -- --desktop",
        checked_at_unix_s: 0,
        retry_after_unix_s: null,
      };
    },
    set_update_pref: ({ action, version = null, enabled = null } = {}) => {
      state.update ??= handlers.check_update({ manual: false });
      if (action === "skip") state.update.skipped_version = version;
      if (action === "dismiss") state.update.dismissed_version = version;
      if (action === "clear_skip") {
        state.update.skipped_version = null;
        state.update.dismissed_version = null;
      }
      if (action === "set_auto") state.update.auto_check = Boolean(enabled);
      return structuredClone(state.update);
    },
    open_release_url: ({ url }) => {
      state.openedUrls ??= [];
      state.openedUrls.push(url);
      return null;
    },
  };
  return {
    mock: true,
    state,
    invoke: async (cmd, args = {}) => {
      if (!(cmd in handlers)) throw new Error(`unknown command ${cmd}`);
      return handlers[cmd](args);
    },
  };
}
