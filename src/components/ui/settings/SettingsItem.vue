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
        
        <div class="min-w-[40cqi]"
            :class="isLight ? 'text-accent-600 fill-accent-600' : 'text-accent-100 fill-accent-100'">
            <HStack alignment="center" :spacing="2" class="px-5 py-3">
                <slot name="icon">
                    <component v-if="icon" :is="icon" class="h-6" :variant />
                </slot>
                <slot name="label">
                    <span v-if="label">{{ label }}</span>
                </slot>
            </HStack>
        </div>

        <VStack alignment="trailing" grow class="shrink! h-full w-full min-w-0"> 
            <HStack alignment="center" class="w-full h-full min-w-0">
                <Spacer />
                <slot />
            </HStack>
        </VStack>
    </HStack>
</template>