<script setup lang="ts">
import HStack from '../view/HStack.vue';
import VStack from '../view/VStack.vue';

</script>

<template>
    <VStack class="max-w-full shrink!">
        <HStack class="min-w-0 max-w-full mr-5">
            <slot />
        </HStack>
    </VStack>
</template>