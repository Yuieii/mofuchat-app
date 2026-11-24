import { definePlugin } from "./common";
import { createLogging } from "./logging";
import { useAppI18n } from "../i18n";

export default definePlugin({
    install(app, ...options) {
        document.addEventListener("contextmenu", e => {
            e.preventDefault();
        });

        app.use(createLogging());
        app.use(useAppI18n());
    },
})