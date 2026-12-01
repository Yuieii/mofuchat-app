<script setup lang="ts">
import { MofuRaidRenderer } from '@/stores/events';
import DetailedNotificationRenderer from './DetailedNotificationRenderer.vue';

const { renderer } = defineProps<{
    renderer: MofuRaidRenderer
}>();
</script>

<template>
    <DetailedNotificationRenderer>
        <template #title>
            {{ renderer.fromShared ? $t("events.comments.raid.titleShared") : $t("events.comments.raid.title") }}
        </template>
        <template #subtitle>
            {{ $t("events.comments.raid.description", [$n(renderer.amount, "decimal")], renderer.amount) }}
        </template>
    </DetailedNotificationRenderer>
</template>