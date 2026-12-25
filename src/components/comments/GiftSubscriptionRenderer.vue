<script setup lang="ts">
import { MofuGiftSubscriptionRenderer, MofuGiftSubscriptionRendererV1, MofuGiftSubscriptionRendererV2 } from '@/stores/events';
import DetailedNotificationRenderer from './DetailedNotificationRenderer.vue';
import { computed } from 'vue';

const { renderer } = defineProps<{
    renderer: MofuGiftSubscriptionRenderer
}>();

const recipient = computed(() => {
    const v1 = renderer as unknown as Partial<MofuGiftSubscriptionRendererV1>;
    const v2 = renderer as unknown as Partial<MofuGiftSubscriptionRendererV2>;
    return v2.recipientName ?? v1.recipient_name;
});

const title = computed(() => {
    const tier = renderer.tier;
    if (typeof tier === "string") {
        return recipient.value ? `${tier} 贈訂！` : `收到 ${tier} 贈訂！`;
    }

    return recipient.value ? `層級 ${tier} 贈訂！` : `收到層級 ${tier} 贈訂！`;
});
</script>

<template>
    <DetailedNotificationRenderer>
        <template #title>
            {{ title }}
        </template>
        <template #subtitle>
            <span v-if="recipient">恭喜 {{ recipient }} 獲得贈訂一份！</span>
            <span v-else>恭喜被砸中啦！</span>
        </template>
    </DetailedNotificationRenderer>
</template>