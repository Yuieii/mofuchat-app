<script setup lang="ts">
import { MofuCommunitySubGiftRenderer } from '@/stores/events';
import DetailedNotificationRenderer from './DetailedNotificationRenderer.vue';
import { computed } from 'vue';

const { renderer } = defineProps<{
    renderer: MofuCommunitySubGiftRenderer
}>();

const title = computed(() => {
    const tier = renderer.tier;
    if (typeof tier === "string") {
        return `${tier} 贈訂！`
    }

    return `層級 ${tier} 贈訂！`
});
</script>

<template>
    <DetailedNotificationRenderer>
        <template #title>
            {{ title }}
        </template>
        <template #subtitle>
            送出了 {{ renderer.amount }} 份贈訂！
        </template>
    </DetailedNotificationRenderer>
</template>