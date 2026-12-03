import App from "@/pages/App.vue";
import Settings from "@/pages/Settings.vue";
import Logs from "@/pages/Logs.vue";
import WidgetGallery from "./pages/WidgetGallery.vue";
import { bootstrap } from "./bootstrap.ts";
import Changelogs from "./pages/Changelogs.vue";

const component = (() => {
    switch (location.pathname) {
        case "/settings.html":
            return Settings;
        case "/logs.html":
            return Logs;
        case "/changelogs.html":
            return Changelogs;
        default:
            return App;
    }
})();

await bootstrap(component);