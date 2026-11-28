import { definePlugin } from "./common";
import { createLogging } from "./logging";
import { useAppI18n } from "../i18n";
import { platform } from "@tauri-apps/plugin-os";

export default definePlugin({
    install(app, ...options) {
        document.addEventListener("contextmenu", e => {
            e.preventDefault();
        });

        document.addEventListener("keydown", e => {
            const modifier = platform() === "macos" ? "Meta" : "Control";
            if (e.code == "KeyR" && e.getModifierState(modifier)) {
                location.href = location.href;
            }
        });

        app.use(createLogging());
        app.use(useAppI18n());
    },
})