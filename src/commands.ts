import { invoke } from "@tauri-apps/api/core";
import {Service} from "./stores/config.ts";

export const Commands = {
    clearComments() {
        return invoke<void>("clear_comments");
    },

    deleteComment(id: string) { 
        return invoke<void>("delete_comment", { id });
    },

    openSettingsWindow() {
        return invoke<void>("open_settings_window");
    },

    openLogsWindow() {
        return invoke<void>("open_logs_window");
    },

    readLogs() {
        return invoke<string>("read_logs");
    },

    checkSupportsUrl(service: Service) {
        return invoke<boolean>("check_supports_url", { service });
    },

    toggleChannel(serviceId: string) {
        return invoke<void>("toggle_channel", { serviceId });
    },
};