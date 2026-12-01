<script setup lang="ts">
import { MofuGiftSubscriptionRenderer } from '@/stores/events';
import DetailedNotificationRenderer from './DetailedNotificationRenderer.vue';
import { computed } from 'vue';

const { renderer } = defineProps<{
    renderer: MofuGiftSubscriptionRenderer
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
            恭喜 {{ renderer.recipientName }} 獲得贈訂一份！
        </template>
    </DetailedNotificationRenderer>
</template>