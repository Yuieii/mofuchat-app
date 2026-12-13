import App from "@/pages/App.vue";
import MainPage from "@/pages/MainPage.vue";
import Settings from "@/pages/Settings.vue";
import Logs from "@/pages/Logs.vue";
import Changelogs from "./pages/Changelogs.vue";

import { ConfigStore } from "./stores/config.ts";
import { createApp } from "vue";
import plugins from "./plugins";

import { createRouter, createWebHistory } from "vue-router";

const router = createRouter({
    history: createWebHistory(),
    routes: [
        { path: "/", name: "main", component: MainPage },
        { path: "/settings", alias: ["/settings.html"], name: "settings", component: Settings },
        { path: "/logs", alias: ["/logs.html"], name: "logs", component: Logs },
        { path: "/changelogs", alias: ["/changelogs.html"], name: "changelogs", component: Changelogs },
    ]
});

await ConfigStore.loadConfig();

createApp(App)
    .use(plugins)
    .use(router)
    .mount("#app");