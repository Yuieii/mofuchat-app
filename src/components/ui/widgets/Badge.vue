<script setup lang="ts">
import HStack from '../view/HStack.vue';

</script>

<template>
    <HStack class="bg-app-subtext rounded-full overflow-clip">
        <span :class="[
            'text-xs',
            'bg-subtle-bg-4', 'text-app-text-inv', 'fill-app-text-inv',
            'px-2', 'py-1', 'leading-[1]', 'rounded-full', 'font-normal'
        ]">
            <slot />
        </span>
    </HStack>
</template>