<script setup lang="ts">
import { computed, toRef } from 'vue';
import { ConfigStore } from '../../stores/config.ts';
import { EventStore, MofuComment, MofuEvent, MofuEventTypeLookup } from '../../stores/events';
import CommentRenderer from '../comments/CommentRenderer.vue';
import { AppTooltip } from '../ui/tooltip/index.ts';
import { FontAwesome } from '../ui/icons/index.ts';
import ContainerDebug from '../ContainerDebug.vue';
import { Commands } from '../../commands.ts';

import { useI18n } from "vue-i18n";

const { t } = useI18n();

const { comment } = defineProps<{
    comment: MofuComment
}>();

function serviceCssColor() {
    const color = comment.color;
    return `rgb(${color.r} ${color.g} ${color.b})`;
}

function getDateString(timestamp: number) {
    return new Date(timestamp).toLocaleString("zh-tw", {
        dateStyle: "short",
    });
}

const service = ConfigStore.config(c => c.services.find(s => s.id == comment.id));

function getServiceName() {
    return service?.name ?? t("events.unknownService");
}

const serviceName = computed(() => getServiceName());

function getTimeString(timestamp: string) {
    return new Date(timestamp).toLocaleString("en", {
        timeStyle: "medium",
    });
}

// @ts-ignore
function filterEvent<E extends MofuEvent, K extends keyof MofuEventTypeLookup>(event: E, type: K): event is MofuEvent<K> {
    return event.event === type;
}

function removeComment() {
    Commands.deleteComment(comment.data.id);
}

function getRepliedComment() {
    if (!comment.data.replyCommentId) return undefined;

    const reply = EventStore.events
        .filter(e => filterEvent(e, "commentCreated"))
        .map(e => e.data)
        .find(c => c.data.id === comment.data.replyCommentId);

    return reply;
}

function goToReply() {
    if (!replyComment.value) return;
    location.href = `#mofu-comment-${replyComment.value.data.id}`;
}

const redemption = computed(() => comment.service === 'twitch' ? comment.data?.redemption : undefined);
const reward = computed(() => comment.service === 'twitch' ? comment.data?.reward : undefined);

const replyComment = toRef(() => getRepliedComment());

// Required for Tailwind to see these class names.
const magic = [
    "before:bg-(image:--color-cosmic-abyss)",
    "before:bg-(image:--color-rainbow-eclipse)",
];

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
    <div class="flex flex-col mx-2 my-1 text-accent-700 fill-accent-700 dark:text-accent-100 dark:fill-accent-100">
        <!-- Reply container -->
        <div v-if="comment.data.replyCommentId" @click="goToReply()" class="z-1 shrink-0 mx-5 px-3 pb-[0.1em] gap-2 flex flex-row bg-[#f7ebf144] dark:bg-accent-800 dark:bg-accent-alpha-50 backdrop-blur-lg rounded-lg rounded-b-none h-8 border-1 border-b-0 border-accent-200 dark:border-accent-700 overflow-hidden items-center transition duration-200 hover:scale-[1.01] cursor-pointer">
            <div class="shrink-0">
                <FontAwesome.Reply class="h-4" />
            </div>
            <div v-if="replyComment" class="grow flex flex-row gap-2 min-w-0 mask-linear-90 mask-linear-from-[calc(100%_-_2em)] mask-linear-to-[100%]">
                <div class="shrink-0 flex flex-row items-center gap-2">
                    <div class="shrink-0"><img :src="replyComment.data.profileImage" class="w-4.5 aspect-square rounded-full" alt="" /></div>
                    <div class="flex flex-row items-end gap-1">
                        <span class="shrink-0">{{ replyComment.data.displayName ?? replyComment.data.name }}</span>
                        <span v-if="replyComment.data.displayName" class="text-xs opacity-50 shrink-0 before:content-['('] after:content-[')']">{{ replyComment.data.name }}</span>
                    </div>
                </div>
                <div class="grow min-w-0 relative flex flex-col">
                    <div class="w-[1000vw] align-middle -translate-y-[4%]">
                        <CommentRenderer v-for="renderer in getProcessedComment(replyComment).data.renderers" :renderer />
                    </div>
                </div>
            </div>
            <div v-else class="grow flex flex-row min-w-0">
                <span class="shrink-0">{{ $t("events.comments.replySourceUnavailable") }}</span>
            </div>
        </div>

        <!-- Comment container -->
        <div class="relative" :id="`mofu-comment-${comment.data.id}`">
            <!-- Back layer -->
            <div
                class="absolute -inset-1 -z-[1000] rounded-xl overflow-hidden blur-[0.66em] before:content-[] before:block before:w-screen before:h-screen"
                :class="(comment.data.effect && comment.data.effect !== 'gigantified') ? `before:absolute before:left-[50%] before:top-[50%] before:animate-rainbow-eclipse before:bg-(image:--color-${comment.data.effect})` : ''">
            </div>
            <!-- Front layer -->
            <div class="z-2 shrink-0 flex flex-row bg-accent-60 bg-accent-alpha-70 dark:bg-accent-700 dark:bg-accent-alpha-70 rounded-l-lg rounded-xl items-stretch border-1 border-accent-200 dark:border-accent-600 overflow-hidden">
                <div class="shrink-0 w-1.5" :style="{ background: serviceCssColor() }"></div>

                <div class="grow flex flex-row gap-3 items-start px-3 py-2">
                    <div class="shrink-0 py-1">
                        <img :src="comment.data.profileImage" class="w-10 aspect-square rounded-full" alt="" />
                    </div>

                    <div class="grow relative flex flex-col gap-1 min-w-0">
                        <div class="flex flex-row items-center gap-1">
                            <div class="flex flex-row shrink-0 items-baseline gap-1">
                                <span class="shrink-0 select-text">{{ comment.data.displayName ?? comment.data.name }}</span>
                                <span v-if="comment.data.displayName" class="select-text text-xs opacity-50 shrink-0 before:content-['('] after:content-[')']">{{ comment.data.name }}</span>
                            </div>
                            <div class="inline-flex shrink-0" v-for="badge in comment.data.badges">
                                <img class="w-4 aspect-square rounded-sm" :src="badge.url" :alt="badge.label" />
                            </div>
                        </div>

                        <div v-if="redemption && reward" class="flex flex-col gap-1 min-w-0">
                            <div class="flex flex-row self-start items-center py-2 rounded-lg bg-accent-400 bg-accent-alpha-20 dark:bg-accent-200 dark:bg-accent-alpha-20 min-w-0">
                                <div class="shrink-0 flex flex-col px-3">
                                    <img v-if="reward.image" :src="reward.image.url_4x" class="w-10 h-10" alt="Reward" />
                                    <div v-else class="bg-accent-700 dark:bg-accent-100 mask-(--mofu-reward-image) mask-contain w-10 h-10" :style="{ '--mofu-reward-image': `url(${reward.default_image.url_4x})` }" />
                                </div>
                                <div class="grow flex flex-col pr-3 min-w-0">
                                    <!-- @vue-ignore -->
                                    <span class="text-xs text-nowrap" v-if="reward.bits ?? reward.bits_cost"><!-- @vue-ignore -->{{ $t("events.comments.twitch.redeemedBits", [$n(reward.bits, "decimal")], reward.bits ?? reward.bits_cost) }}</span>
                                    <span class="text-xs text-nowrap" v-else><!-- @vue-ignore -->{{ $t("events.comments.twitch.redeemedChannelPoints", [$n(reward.cost, "decimal")], reward.cost) }}</span>
                                    <span class="text-base -my-[1.5px]">{{ reward.title }}</span>
                                    <span class="text-xs opacity-70">{{ reward.prompt || $t("events.comments.twitch.rewardPromptFallback") }}</span>
                                </div>
                            </div>

                            <div v-if="redemption.user_input">
                                <CommentRenderer v-for="renderer in getProcessedComment(comment).data.renderers" class="select-text" :renderer />
                            </div>
                        </div>

                        <!-- Comment content. -->
                        <div v-if="!redemption || !reward" class="mr-1 -mt-1">
                            <CommentRenderer v-for="renderer in getProcessedComment(comment).data.renderers" class="select-text" :renderer />
                        </div>

                        <div class="absolute -top-1 -right-1 flex flex-col align-end group">
                            <div class="bg-accent-150 bg-accent-alpha-50 dark:bg-accent-650 dark:bg-accent-alpha-50 backdrop-blur-lg rounded-full py-1 px-1 divide-x-1 text-[11px] text-right flex flex-row group-hover:opacity-0 group-hover:h-0 group-hover:-z-10">
                                <span class="px-1.5 border-accent-300 shrink-0 opacity-50">{{ serviceName }}</span>
                                <span class="px-1.5 border-accent-300 shrink-0 opacity-50">{{ getTimeString(comment.data.timestamp) }}</span>
                            </div>
                            <div class="-my-1.5 text-[13px] flex-row hidden group-hover:flex justify-end">
                                <div class="divide-x-1 shrink-0 backdrop-blur-lg leading-[1] rounded-full text-sm outline-none overflow-hidden">
                                    <!-- <AppTooltip.Root class="border-accent-200" position-area="bottom">
                                        <AppTooltip.Activator>
                                            <button
                                                class="px-[0.9em] py-[0.4em] fill-accent-700 disabled:opacity-50 bg-accent-200 bg-accent-alpha-50 enabled:hover:bg-accent-250 enabled:hover:bg-accent-alpha-70 enabled:active:bg-accent-300 enabled:active:bg-accent-alpha-70 transition duration-200">
                                                <FontAwesome.Ban class="h-4" />
                                            </button>
                                        </AppTooltip.Activator>
                                        <AppTooltip.Content>
                                            <span>{{ $t("events.comments.block") }}</span>
                                        </AppTooltip.Content>
                                    </AppTooltip.Root>
                                    <AppTooltip.Root class="border-accent-200" position-area="bottom">
                                        <AppTooltip.Activator>
                                            <button
                                                class="px-[0.9em] py-[0.4em] fill-accent-700 disabled:opacity-50 bg-accent-200 bg-accent-alpha-50 enabled:hover:bg-accent-250 enabled:hover:bg-accent-alpha-70 enabled:active:bg-accent-300 enabled:active:bg-accent-alpha-70 transition duration-200">
                                                <FontAwesome.Copy class="h-4" />
                                            </button>
                                        </AppTooltip.Activator>
                                        <AppTooltip.Content>
                                            <span>{{ $t("events.comments.copyComment") }}</span>
                                        </AppTooltip.Content>
                                    </AppTooltip.Root> -->
                                    <AppTooltip.Root class="border-accent-200" position-area="bottom">
                                        <AppTooltip.Activator>
                                            <button
                                                class="px-[0.9em] py-[0.4em] fill-accent-700 disabled:opacity-50 bg-accent-200 bg-accent-alpha-50 enabled:hover:bg-accent-250 enabled:hover:bg-accent-alpha-70 enabled:active:bg-accent-300 enabled:active:bg-accent-alpha-70 transition duration-200"
                                                @click="removeComment()">
                                                <FontAwesome.Trash class="h-4" />
                                            </button>
                                        </AppTooltip.Activator>
                                        <AppTooltip.Content>
                                            <span>{{ $t("general.actions.remove") }}</span>
                                        </AppTooltip.Content>
                                    </AppTooltip.Root>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>

    </div>
</template>
