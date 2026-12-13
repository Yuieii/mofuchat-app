<script setup lang="ts">
import { MofuNotificationRenderer } from '@/stores/events';
import { h, VNode } from 'vue';
import RedeemableRenderer from './RedeemableRenderer.vue';
import WatchStreakRenderer from './WatchStreakRenderer.vue';
import PaidSubscriptionRenderer from './PaidSubscriptionRenderer.vue';
import RaidRenderer from './RaidRenderer.vue';
import CommunitySubGiftRenderer from './CommunitySubGiftRenderer.vue';
import GiftSubscriptionRenderer from './GiftSubscriptionRenderer.vue';
import OneCommeNoticeRenderer from './OneCommeNoticeRenderer.vue';

const { renderer } = defineProps<{
    renderer: MofuNotificationRenderer
}>();

function render(): VNode | null { 
    switch (renderer.type) {
        case "raid":
            return h(RaidRenderer, {
                renderer
            });

        case "watchStreak":
            return h(WatchStreakRenderer, {
                renderer
            });
            
        case "paidSubscription":
            return h(PaidSubscriptionRenderer, {
                renderer
            });

        case "communitySubGift":
            return h(CommunitySubGiftRenderer, {
                renderer
            });

        case "giftSubscription":
            return h(GiftSubscriptionRenderer, {
                renderer
            });

        case "redeemable":
            return h(RedeemableRenderer, {
                renderer
            });

        case "onecommeNotice":
            return h(OneCommeNoticeRenderer);

        default:
            return h("span", () => renderer);
    }
}
</script>

<template>
    <component :is="() => render()" />
</template>