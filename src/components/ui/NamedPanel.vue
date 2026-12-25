<script setup lang="ts">
import VStack from "./view/VStack.vue";
import HStack from "./view/HStack.vue";

const { heading } = defineProps < {
    heading: string
}>();
</script>

<template>
    <VStack alignment="stretch" class="max-h-full h-full">
        <HStack alignment="center" class="justify-between rounded-t-lg backdrop-blur-xl z-1 border-b-1 border-b-[#0003] bg-surface-bg-1">
            <span class="text-app-text-muted text-sm px-3 py-2 text-nowrap">{{ heading ?? "" }}</span>
            <HStack class="text-app-text-muted fill-app-text-muted text-sm h-full">
                <slot name="toolbar" />
            </HStack>
        </HStack>
        <div class="grow overflow-x-hidden overflow-y-auto overscroll-contain min-h-0">
            <VStack alignment="leading" class="min-h-0 h-full">
                <slot />
            </VStack>
        </div>
    </VStack>
</template>