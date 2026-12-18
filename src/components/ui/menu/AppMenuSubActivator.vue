<script setup lang="ts">
import { Menu } from "@vuetify/v0";
import { FontAwesome } from "../icons";
import { menuItemCommonStyles } from "./styles";
import { useTheme } from "@/composables";
import HStack from "../view/HStack.vue";
import Spacer from "../view/Spacer.vue";

function getClasses() {
    const defaults = [
        ...menuItemCommonStyles
    ];

    defaults.push("text-app-subtext", "fill-app-subtext");
    return defaults.join(" ");
}
</script>

<template>
    <Menu.SubActivator :as="HStack" alignment="center" :class="getClasses()">
        <slot />
        <Spacer class="min-w-3" />
        <FontAwesome.ChevronRight class="h-4" />
    </Menu.SubActivator>
</template>