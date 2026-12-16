<script setup lang="ts">
import { PRODUCT_NAME, releaseVersion } from '@/constants';
import VStack from './view/VStack.vue';
import HStack from './view/HStack.vue';
import MofuChatIcon from "./MofuChatIcon.vue";

const { version } = defineProps<{
    version?: string;
}>();

</script>

<template>
    <HStack alignment="center" :style="{ gap: '0.33em' }" class="select-none text-accent-700 fill-accent-700 dark:text-accent-100 dark:fill-accent-100">
        <MofuChatIcon class="h-[1.8em]" />
        <VStack alignment="leading" :style="{ gap: '0.15em', fontWeight: '700' }">
            <span class="leading-[1]">{{ PRODUCT_NAME }}</span>
            <span class="leading-[1] text-[80%] opacity-50">{{ version ?? releaseVersion() }}</span>
        </VStack>
    </HStack>
</template>