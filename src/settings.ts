import { createApp } from "vue";
import Settings from "./Settings.vue";

import { eventBus, messages } from "./i18n";
import { createI18n } from "vue-i18n";

document.addEventListener("contextmenu", e => {
    e.preventDefault();
});

const i18n = createI18n({
    legacy: false,
    locale: "en",
    fallbackLocale: "zh-Hant",
    messages
});

eventBus.on("langMessageUpdated", ev => { 
    console.log(ev);
    i18n.global.setLocaleMessage(ev.lang, ev.messages as any);
});

createApp(Settings)
    .use(i18n)
    .mount("#app");