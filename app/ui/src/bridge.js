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
      return { clients: state.clients, port_available: !state.running, upstreams: state.status?.upstreams ?? [] };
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
