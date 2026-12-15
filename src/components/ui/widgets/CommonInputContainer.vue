<script setup lang="ts">
import VStack from '../view/VStack.vue';

</script>

<template>
    <VStack class="min-w-0 overflow-x-hidden overflow-y-hidden text-nowrap text-ellipsis outline-none rounded-lg border text-sm fill-accent-selectmenu-text text-accent-selectmenu-text border-accent-selectmenu-border bg-accent-selectmenu-bg backdrop-blur-xl">
        <slot />
    </VStack>
</template>