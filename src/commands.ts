import { invoke } from "@tauri-apps/api/core";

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

    checkSupportsUrl(url: string) {
        return invoke<boolean>("check_supports_url", { url });
    },

    toggleChannel(serviceId: string) {
        return invoke<void>("toggle_channel", { serviceId });
    },
};