<script setup lang="ts">
import type { Component } from "vue";
import type { IconVariant } from "../icons";
import { useTheme } from "@/composables";
import HStack from "../view/HStack.vue";
import Spacer from "../view/Spacer.vue";
import VStack from "../view/VStack.vue";

const { isLight } = useTheme();

const { icon, label, variant } = defineProps<{
    icon?: Component,
    variant?: IconVariant,
    label?: string
}>();
</script>

<template>
    <HStack alignment="center" class="@container-[inline-size] justify-between gap-1 bg-subtle-bg-3 border-subtle-border-2">
        <slot />
    </HStack>
</template>