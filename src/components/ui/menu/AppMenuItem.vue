<script setup lang="ts">
import { Menu } from "@vuetify/v0";
import { menuItemCommonStyles } from "./styles";
import { useTheme } from "@/composables";

const { isLight } = useTheme();

const { itemStyle } = defineProps<{
    itemStyle?: "normal" | "destructive"
}>();

function getClasses() {
    const defaults = [...menuItemCommonStyles];

    switch (itemStyle ?? "normal") {
        case "destructive":
            defaults.push("text-rose-400", "fill-rose-400");
            break;

        default:
            defaults.push("text-app-subtext", "fill-app-subtext");
            break;
    }

    return defaults.join(" ");
}
</script>

<template>
    <Menu.Item :class="getClasses()" v-bind="$attrs"
        @keydown.enter="$emit('click')"
        @keydown.space="$emit('click')">
        <slot />
    </Menu.Item>
</template>