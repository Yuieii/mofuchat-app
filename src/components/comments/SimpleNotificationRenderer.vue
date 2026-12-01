<script setup lang="ts">
import VStack from '../ui/view/VStack.vue';
import { commonContainerClasses } from './index.ts';
</script>

<template>
    <VStack alignment="leading" class="px-3 min-w-0" :class="commonContainerClasses">
        <span class="text-base -my-[1.5px]"><slot /></span>
    </VStack>
</template>