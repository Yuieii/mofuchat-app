import { createApp } from "vue";
import Settings from "./Settings.vue";
import plugins from "./plugins/index.ts";

createApp(Settings)
    .use(plugins)
    .mount("#app");