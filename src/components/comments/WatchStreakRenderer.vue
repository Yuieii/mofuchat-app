<script setup lang="ts">
import { MofuWatchStreakRenderer } from '@/stores/events';
import DetailedNotificationRenderer from './DetailedNotificationRenderer.vue';

const { renderer } = defineProps<{
    renderer: MofuWatchStreakRenderer
}>();
</script>

<template>
    <DetailedNotificationRenderer>
        <template #title>
            達成連續觀看紀錄！
        </template>
        <template #subtitle>
            目前已連續觀賞 {{ renderer.amount }} 場實況！
        </template>
    </DetailedNotificationRenderer>
</template>