<script setup lang="ts">
import VStack from '../view/VStack.vue';

</script>

<template>
    <VStack :class="[
        'min-w-0', 'overflow-x-hidden', 'overflow-y-hidden', 'text-nowrap', 'text-ellipsis', 'outline-none', 'rounded-lg', 'border', 'text-sm',
        'fill-accent-input-text', 'text-accent-input-text', 'border-accent-input-border', 'bg-accent-input-bg', 'backdrop-blur-xl'
    ]">
        <slot />
    </VStack>
</template>