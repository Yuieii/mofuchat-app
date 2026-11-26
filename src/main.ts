import App from "./App.vue";
import Settings from "./Settings.vue";
import { bootstrap } from "./bootstrap.ts";
import Logs from "./Logs.vue";

const component = (() => {
    switch (location.pathname) {
        case "/settings.html":
            return Settings;
        case "/logs.html":
            return Logs;
        default:
            return App;
    }
})();

await bootstrap(component);