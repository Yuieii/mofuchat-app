<script setup lang="ts">
import { PRODUCT_NAME, productVersion } from '@/constants';
import VStack from './view/VStack.vue';
import HStack from './view/HStack.vue';
import MofuChatIcon from "@/assets/mofuchat.svg?component";

</script>

<template>
    <HStack alignment="center" :spacing="1.5" class="pt-2 pb-4 text-accent-700 fill-accent-700 dark:text-accent-100 dark:fill-accent-100">
        <MofuChatIcon class="h-[1.8em]" />
        <VStack alignment="leading" :spacing="0.5">
            <span class="leading-[1]">{{ PRODUCT_NAME }}</span>
            <span class="leading-[1] text-[80%] opacity-50">{{ productVersion() }}</span>
        </VStack>
    </HStack>
</template>