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
    <HStack alignment="center" class="@container-[inline-size] justify-between gap-1 bg-accent-alpha-40"
        :class="isLight ? 'bg-accent-100 border-accent-200' : 'bg-accent-400 border-accent-500'">
        <slot />
    </HStack>
</template>