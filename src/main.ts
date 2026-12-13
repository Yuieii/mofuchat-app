import App from "@/pages/App.vue";
import MainPage from "@/pages/MainPage.vue";
import Settings from "@/pages/Settings.vue";
import Logs from "@/pages/Logs.vue";
import Changelogs from "./pages/Changelogs.vue";

import { ConfigStore } from "./stores/config.ts";
import { createApp } from "vue";
import plugins from "./plugins";

import { createRouter, createWebHistory } from "vue-router";
import CommentsLogSearch from "./pages/CommentsLogSearch.vue";

const router = createRouter({
    history: createWebHistory(),
    routes: [
        { path: "/", name: "main", component: MainPage },
        { path: "/settings", name: "settings", component: Settings },
        { path: "/logs", name: "logs", component: Logs },
        { path: "/changelogs", name: "changelogs", component: Changelogs },
        { path: "/comments/search", name: "commentsLogSearch", component: CommentsLogSearch },
    ]
});

await ConfigStore.loadConfig();

createApp(App)
    .use(plugins)
    .use(router)
    .mount("#app");