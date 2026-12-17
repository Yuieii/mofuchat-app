import Splash from "./pages/Splash.vue";
import { createApp } from "vue";

document.addEventListener("contextmenu", e => {
    e.preventDefault();
});

createApp(Splash)
    .mount("#app");