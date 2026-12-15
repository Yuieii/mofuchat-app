<script setup lang="ts">
import { Menu } from "@vuetify/v0";
import { FontAwesome } from "../icons";
import { menuItemCommonStyles } from "./styles";
import { useTheme } from "@/composables";
import HStack from "../view/HStack.vue";
import Spacer from "../view/Spacer.vue";

const { isLight } = useTheme();

function getClasses() {
    const defaults = [
        ...menuItemCommonStyles
    ];

    if (isLight.value) {
        defaults.push("text-accent-500", "fill-accent-500");
    } else {
        defaults.push("text-accent-200", "fill-accent-200");
    }

    return defaults.join(" ");
}
</script>

<template>
    <Menu.SubActivator :as="HStack" alignment="center" :class="getClasses()">
        <slot />
        <Spacer class="min-w-3" />
        <FontAwesome.ChevronRight class="h-4 " />
    </Menu.SubActivator>
</template>