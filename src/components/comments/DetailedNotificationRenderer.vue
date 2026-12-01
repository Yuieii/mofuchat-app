<script setup lang="ts">
import VStack from '../ui/view/VStack.vue';
import { commonContainerClasses } from './index.ts';
</script>

<template>
    <VStack alignment="leading" class="px-3 min-w-0" :class="commonContainerClasses">
        <span class="text-base -my-[1.5px]"><slot name="title" /></span>
        <span class="text-xs opacity-70"><slot name="subtitle" /></span>
    </VStack>
</template>