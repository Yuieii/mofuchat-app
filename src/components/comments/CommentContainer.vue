<script setup lang="ts">
import { toRef } from 'vue';
import I18n from '../i18n.ts';
import HStack from '../ui/view/HStack.vue';
import VStack from '../ui/view/VStack.vue';
import { ConfigStore } from '@/stores/config.ts';
import { MofuComment } from '@/stores/events/typings.ts';
import Image from '../ui/widgets/Image.vue';
import NotificationRenderer from './NotificationRenderer.vue';
import CommentRenderer from './CommentRenderer.vue';

const { comment } = defineProps<{
    comment: MofuComment
}>();

const markSharedChatComment = toRef(() => {
    return ConfigStore.config(c => c.config.platform.twitch.sharedChatMarkForeignComment) ?? true;
});

function getProcessedComment(comment: MofuComment) {
    if (comment.service !== "twitch") {
        return comment;
    }

    if (comment.data.effect !== "gigantified") {
        return comment;
    }

    const renderer = comment.data.renderers.findLast(r => r.type === "emote");
    if (renderer) {
        renderer.gigantified = true;
    }

    return comment;
}

</script>

<template>
    <VStack :spacing="1" class="min-w-0">
        <HStack>
            <I18n keypath="events.comments.sharedChat.source" :tag="HStack" alignment="center" :spacing="1" 
                class="overflow-clip self-start mb-1 px-3 py-1.5 rounded-lg bg-accent-400 bg-accent-alpha-20 dark:bg-accent-200 dark:bg-accent-alpha-20 min-w-0 select-none! text-xs" 
                v-if="markSharedChatComment && comment.service === 'twitch' && comment.data.sourceRoom" 
                v-for="sourceRoom in [comment.data.sourceRoom].filter(r => !r.isOwn)">
                <HStack alignment="center" :spacing="1">
                    <div class="shrink-0">
                        <Image width="calc(var(--spacing) * 5)" :src="sourceRoom.profileImage" class="aspect-square rounded-full" alt="" />
                    </div>
                    <HStack alignment="baseline" :spacing="1">
                        <span class="shrink-0 select-text">{{ sourceRoom.name }}</span>
                        <span class="select-text text-xs opacity-50 shrink-0 before:content-['('] after:content-[')']">{{ sourceRoom.login }}</span>
                    </HStack>
                </HStack>
            </I18n>
        </HStack>
        <NotificationRenderer v-for="renderer in getProcessedComment(comment).data.notificationRenderers" class="select-text" :renderer />
        <div class="mr-1 -mt-1">
            <CommentRenderer v-for="renderer in getProcessedComment(comment).data.renderers" class="select-text" :renderer />
        </div>
    </VStack>
</template>