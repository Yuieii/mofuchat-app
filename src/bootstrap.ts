import { ConfigStore } from "./stores/config.ts";
import { Component, createApp } from "vue";
import plugins from "./plugins";

export async function bootstrap(rootComponent: Component, rootProps?: Record<string, unknown>) {
    await ConfigStore.loadConfig();

    createApp(rootComponent, rootProps)
        .use(plugins)
        .mount("#app");
}