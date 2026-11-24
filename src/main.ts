import { createApp } from "vue";
import App from "./App.vue";
import plugins from "./plugins/index.ts";

createApp(App)
    .use(plugins)
    .mount("#app");   