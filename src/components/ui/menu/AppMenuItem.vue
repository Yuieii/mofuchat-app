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
            if (isLight.value) {
                defaults.push("text-accent-500", "fill-accent-500");
            } else {
                defaults.push("text-accent-200", "fill-accent-200");
            }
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