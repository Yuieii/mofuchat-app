<script setup lang="ts">
import { MofuPaidSubscriptionRenderer } from '@/stores/events';
import DetailedNotificationRenderer from './DetailedNotificationRenderer.vue';
import { computed } from 'vue';
import SimpleNotificationRenderer from './SimpleNotificationRenderer.vue';

const { renderer } = defineProps<{
    renderer: MofuPaidSubscriptionRenderer
}>();

const title = computed(() => {
    const tier = renderer.tier;
    if (typeof tier === "string") {
        return `${tier} 訂閱！`
    }

    return `層級 ${tier} 訂閱！`
});

const subtitle = computed(() => { 
    if (renderer.cumulative && renderer.cumulative != renderer.streak) {
        return `已經訂閱了 ${renderer.cumulative} 個月！`;
    }
    if (renderer.streak && renderer.cumulative != renderer.streak) {
        return `連續訂閱了 ${renderer.streak} 個月！`;
    }
    if (renderer.cumulative && renderer.cumulative === renderer.streak) {
        return `從一開始就連續訂閱了 ${renderer.streak} 個月！`;
    }    
});
</script>

<template>
    <SimpleNotificationRenderer v-if="!subtitle">
        {{ title }}
    </SimpleNotificationRenderer>
    <DetailedNotificationRenderer v-else>
        <template #title>
            {{ title }}
        </template>
        <template #subtitle>
            {{ subtitle }}
        </template>
    </DetailedNotificationRenderer>
</template>