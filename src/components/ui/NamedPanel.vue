<script setup lang="ts">
import { useTheme } from "@/composables";
import VStack from "./view/VStack.vue";
import HStack from "./view/HStack.vue";

const { heading } = defineProps < {
    heading: string
}>();

const { isLight } = useTheme();
</script>

<template>
    <VStack alignment="stretch" class="max-h-full h-full">
        <HStack alignment="center" class="justify-between rounded-t-lg backdrop-blur-xl z-1 border-b-1 border-b-[#0003]"
            :class="isLight ? 'bg-white' : 'bg-accent-600'">
            <span class="text-accent-400 dark:text-accent-200 text-sm px-3 py-2 text-nowrap">{{ heading ?? "" }}</span>
            <div class="text-accent-400 dark:text-accent-200 text-sm px-3 py-2">
                <slot name="toolbar" />
            </div>
        </HStack>
        <div class="grow overflow-x-hidden overflow-y-auto overscroll-contain min-h-0">
            <VStack alignment="leading" class="min-h-0 h-full">
                <slot />
            </VStack>
        </div>
    </VStack>
</template>