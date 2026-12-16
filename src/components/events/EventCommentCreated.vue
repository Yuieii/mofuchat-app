<script setup lang="ts">
import { ConfigStore } from "@/stores/config.ts";
import { EventStore, MofuComment, MofuCommentRenderer, MofuEvent, MofuEventTypeLookup } from "@/stores/events";
import { Commands } from "@/backend/index.ts";

import { computed, inject, toRef } from "vue";
import CommentRenderer from "../comments/CommentRenderer.vue";
import { AppTooltip } from "../ui/tooltip/index.ts";
import { FontAwesome } from "../ui/icons/index.ts";

import { useI18n } from "vue-i18n";
import VStack from "../ui/view/VStack.vue";
import HStack from "../ui/view/HStack.vue";
import NotificationRenderer from "../comments/NotificationRenderer.vue";
import { AppAlertDialog } from "../ui/dialog/index.ts";
import Image from "../ui/widgets/Image.vue";
import { ref } from "vue";
import MofuChatBrand from "../ui/MofuChatBrand.vue";
import CommentContainer from "../comments/CommentContainer.vue";
import Callout from "../ui/widgets/Callout.vue";
import { Contexts } from "@/context.ts";
import { IS_DEV } from "@/constants.ts";
import { makeConfigRef, useDevMode } from "@/composables/config.ts";
import { useToasts } from "@/toast.ts";
import { Utils } from "@/utils.ts";

const { t } = useI18n();

const events = inject(Contexts.events, () => EventStore.events);

const { comment, canDeleteComment } = defineProps<{
    comment: MofuComment,
    canDeleteComment?: boolean,
}>();

const { notifyPill } = useToasts();

function serviceCssColor() {
    const color = comment.color;
    return `rgb(${color.r} ${color.g} ${color.b})`;
}

function getDateString(timestamp: string) {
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
        hourCycle: "h23",
    });
}

// @ts-ignore
function filterEvent<E extends MofuEvent, K extends keyof MofuEventTypeLookup>(event: E, type: K): event is MofuEvent<K> {
    return event.event === type;
}

const removeCommentDialogOpen = ref(false);

function removeComment() {
    Commands.deleteComment(comment.data.id);
}

function removeCommentConfirm(event: PointerEvent) {
    if (event.getModifierState("Shift")) {
        removeComment();
    } else {
        removeCommentDialogOpen.value = true;
    }
}

function getRepliedComment() {
    if (!comment.data.replyCommentId) return undefined;

    const reply = events()
        .filter(e => filterEvent(e, "commentCreated"))
        .map(e => e.data)
        .find(c => c.data.id === comment.data.replyCommentId);

    return reply;
}

function goToReply() {
    if (!replyComment.value) return;
    location.href = `#mofu-comment-${replyComment.value.data.id}`;
}

const { devMode } = useDevMode();

const redemption = computed(() => comment.service === 'twitch' ? comment.data?.redemption : undefined);
const reward = computed(() => comment.service === 'twitch' ? comment.data?.reward : undefined);

const replyComment = toRef(() => getRepliedComment());

// Required for Tailwind to see these class names.
const magic = [
    "before:bg-(image:--color-cosmic-abyss)",
    "before:bg-(image:--color-rainbow-eclipse)",
];

async function copyComment() {
    const plainText = Utils.commentToPlainText(comment);
    await navigator.clipboard.writeText(plainText);
    notifyPill("已複製", {
        id: "pill-comment-copied",
        variant: "success",
    });
}

async function copyCommentJson() {
    await navigator.clipboard.writeText(JSON.stringify(comment, null, 2));
    notifyPill("已複製 JSON", {
        id: "pill-comment-json-copied",
        variant: "success",
    });
}

function getProcessedComment(comment: MofuComment) {
    if (typeof comment.data.renderers === "undefined") {
        // Definitely from OneComme.
        const renderers = [] as MofuCommentRenderer[];
        const parser = new DOMParser();
        const body = parser.parseFromString(comment.data.comment, "text/html").body;
        for (const child of body.childNodes) {
            if (child instanceof Text) {
                renderers.push({
                    type: "text",
                    content: child.nodeValue!
                });
            } else if (child instanceof HTMLImageElement) {
                renderers.push({
                    type: "emote",
                    url: child.src,
                    name: child.alt,
                });
            }
        }

        comment.data.renderers = renderers;
    }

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
    <VStack class="mx-2 my-1 text-accent-700 fill-accent-700 dark:text-accent-100 dark:fill-accent-100">
        <!-- Reply container -->
        <div v-if="comment.data.replyCommentId" @click="goToReply()" class="z-1 shrink-0 mx-5 px-3 pb-[0.1em] gap-2 flex flex-row bg-accent-60 bg-accent-alpha-70 dark:bg-accent-800 dark:bg-accent-alpha-50 backdrop-blur-lg rounded-lg rounded-b-none h-8 border-1 border-b-0 border-accent-200 dark:border-accent-700 overflow-hidden items-center transition duration-200 hover:scale-[1.01] cursor-pointer">
            <div class="shrink-0">
                <FontAwesome.Reply class="h-4" />
            </div>
            <div v-if="replyComment" class="grow flex flex-row gap-2 min-w-0 mask-linear-90 mask-linear-from-[calc(100%_-_2em)] mask-linear-to-[100%]">
                <HStack alignment="center" :spacing="2">
                    <div class="shrink-0"><img :src="replyComment.data.profileImage" class="w-4.5 aspect-square rounded-full" alt="" /></div>
                    <HStack alignment="bottom" :spacing="1">
                        <span class="shrink-0">{{ replyComment.data.displayName ?? replyComment.data.name }}</span>
                        <span v-if="replyComment.data.displayName" class="text-xs opacity-50 shrink-0 before:content-['('] after:content-[')']">{{ replyComment.data.name }}</span>
                    </HStack>
                </HStack>
                <VStack grow class="min-w-0 relative">
                    <div class="w-[1000vw] align-middle">
                        <CommentRenderer v-for="renderer in getProcessedComment(replyComment).data.renderers" :renderer />
                    </div>
                </VStack>
            </div>
            <div v-else class="grow flex flex-row min-w-0">
                <span class="shrink-0">{{ $t("events.comments.replySourceUnavailable") }}</span>
            </div>
        </div>

        <!-- Comment container -->
        <div class="relative" :id="`mofu-comment-${comment.data.id}`">
            <!-- Back layer -->
            <div
                class="absolute -inset-2 -z-[1000] rounded-xl overflow-hidden blur-[0.33em] before:content-[] before:block before:w-screen before:h-screen"
                :class="(comment.data.effect && comment.data.effect !== 'gigantified') ? `before:absolute before:left-[50%] before:top-[50%] before:animate-rainbow-eclipse before:bg-(image:--color-${comment.data.effect})` : ''">
            </div>
            <!-- Front layer -->
            <div class="z-2 shrink-0 flex flex-row bg-accent-60 bg-accent-alpha-70 dark:bg-accent-700 dark:bg-accent-alpha-70 rounded-l-lg rounded-xl items-stretch border-1 border-accent-200 dark:border-accent-600 overflow-hidden backdrop-saturate-200">
                <div class="shrink-0 w-1.5" :style="{ background: serviceCssColor() }"></div>

                <HStack alignment="top" grow :spacing="3" class="shrink! px-3 py-2 min-w-0">
                    <div class="shrink-0 py-1">
                        <Image :src="comment.data.profileImage" width="calc(var(--spacing) * 10)" class="aspect-square rounded-full" alt="" />
                    </div>

                    <VStack grow :spacing="1" class="shrink! relative min-w-0">
                        <HStack alignment="center" :spacing="1">
                            <AppAlertDialog.Root>
                                <AppAlertDialog.Activator>
                                    <HStack alignment="baseline" :spacing="1" class="cursor-pointer">
                                        <span class="shrink-0 select-text">{{ comment.data.displayName ?? comment.data.name }}</span>
                                        <span v-if="comment.data.displayName && comment.data.displayName != comment.data.name" class="select-text text-xs opacity-50 shrink-0 before:content-['('] after:content-[')']">{{ comment.data.name }}</span>
                                    </HStack>
                                </AppAlertDialog.Activator>
                                <AppAlertDialog.Content>
                                    <AppAlertDialog.SubContent>
                                        <AppAlertDialog.Title no-logo>
                                            <HStack alignment="center" :spacing="2">
                                                <div class="shrink-0 py-1">
                                                    <Image :src="comment.data.profileImage" width="calc(var(--spacing) * 8)" class="aspect-square rounded-full" alt="" />
                                                </div>

                                                <HStack alignment="baseline" :spacing="1" class="select-text mr-10">
                                                    <span>{{ comment.data.displayName ?? comment.data.name }}</span>
                                                    <span v-if="comment.data.displayName && comment.data.displayName != comment.data.name" class="text-sm opacity-50 before:content-['('] after:content-[')']">{{ comment.data.name }}</span>
                                                </HStack>
                                            </HStack>
                                        </AppAlertDialog.Title>
                                        <AppAlertDialog.Description>
                                            <VStack alignment="leading" :spacing="3">
                                                <HStack alignment="top" class="divide-x-1 *:border-accent-500 *:border-accent-alpha-30">
                                                    <VStack class="pr-3 not-first:pl-3" alignment="leading" :spacing="1">
                                                        <span>{{ $t("dialogs.commentDetail.userId") }}</span>
                                                        <span class="select-text leading-[1] inline-flex font-mono rounded-lg px-2 py-1 bg-accent-subtle-bg-2">{{ comment.data.userId }}</span>
                                                    </VStack>
                                                    <VStack class="pr-3 not-first:pl-3" alignment="leading" :spacing="1">
                                                        <span>{{ $t("dialogs.commentDetail.service") }}</span>
                                                        <span class="select-text leading-[1] inline-flex font-mono rounded-lg px-2 py-1 bg-accent-subtle-bg-2">{{ comment.service }}</span>
                                                    </VStack>
                                                </HStack>

                                                <VStack :spacing="1" class="min-w-0 self-stretch">
                                                    <span>{{ $t("dialogs.commentDetail.comment") }}</span>

                                                    <VStack class="px-3 py-2 bg-accent-subtle-bg-1 rounded-xl">
                                                        <NotificationRenderer v-for="renderer in getProcessedComment(comment).data.notificationRenderers" class="select-text" :renderer />
                                                        <div class="mr-1">
                                                            <CommentRenderer v-for="renderer in getProcessedComment(comment).data.renderers" class="select-text" :renderer />
                                                        </div>
                                                    </VStack>
                                                </VStack>
                                            </VStack>
                                        </AppAlertDialog.Description>
                                    </AppAlertDialog.SubContent>
                                    <AppAlertDialog.Close />
                                    <AppAlertDialog.ActionBar>
                                        <AppAlertDialog.Cancel>{{ $t("general.actions.ok") }}</AppAlertDialog.Cancel>
                                    </AppAlertDialog.ActionBar>
                                </AppAlertDialog.Content>
                            </AppAlertDialog.Root>
                            <div class="inline-flex shrink-0" v-for="badge in comment.data.badges">
                                <AppTooltip.Root>
                                    <AppTooltip.Activator>
                                        <Image width="calc(var(--spacing) * 4)" class="aspect-square rounded-sm" :src="badge.url" :alt="badge.label" />
                                    </AppTooltip.Activator>
                                    <AppTooltip.Content>
                                        <span>{{ badge.label }}</span>
                                    </AppTooltip.Content>
                                </AppTooltip.Root>
                            </div>
                        </HStack>

                        <CommentContainer :comment />

                        <AppAlertDialog.Root v-model="removeCommentDialogOpen">
                            <AppAlertDialog.Content>
                                <AppAlertDialog.SubContent>
                                    <AppAlertDialog.Description>
                                        <MofuChatBrand class="pb-3 pt-1" />

                                        <VStack :spacing="2" class="wrap-break-word">
                                            <p>{{ $t("dialogs.commentRemove.description") }}</p>

                                            <HStack alignment="top" grow :spacing="3" class="shrink! px-3 py-2 min-w-0 bg-accent-subtle-bg-2 rounded-md">
                                                <div class="shrink-0 py-1">
                                                    <Image :src="comment.data.profileImage" width="calc(var(--spacing) * 10)" class="aspect-square rounded-full" alt="" />
                                                </div>
                                                <VStack :spacing="1" class="shrink! min-w-0">
                                                    <HStack alignment="center" :spacing="1">
                                                        <HStack alignment="baseline" :spacing="1">
                                                            <span class="shrink-0 select-text">{{ comment.data.displayName ?? comment.data.name }}</span>
                                                            <span v-if="comment.data.displayName && comment.data.displayName != comment.data.name" class="select-text text-xs opacity-50 shrink-0 before:content-['('] after:content-[')']">{{ comment.data.name }}</span>
                                                        </HStack>
                                                        <div class="inline-flex shrink-0" v-for="badge in comment.data.badges">
                                                            <AppTooltip.Root>
                                                                <AppTooltip.Activator>
                                                                    <Image width="calc(var(--spacing) * 4)" class="aspect-square rounded-sm" :src="badge.url" :alt="badge.label" />
                                                                </AppTooltip.Activator>
                                                                <AppTooltip.Content>
                                                                    <span>{{ badge.label }}</span>
                                                                </AppTooltip.Content>
                                                            </AppTooltip.Root>
                                                        </div>
                                                    </HStack>

                                                    <CommentContainer :comment />
                                                </VStack>
                                            </HStack>

                                            <Callout class="text-xs">
                                                {{ $t("dialogs.confirms.skipHint") }}
                                            </Callout>
                                        </VStack>
                                    </AppAlertDialog.Description>
                                </AppAlertDialog.SubContent>
                                <AppAlertDialog.ActionBar>
                                    <AppAlertDialog.Cancel>{{ $t("general.actions.back") }}</AppAlertDialog.Cancel>
                                    <AppAlertDialog.Action @click="removeComment()">{{ $t("general.actions.delete") }}</AppAlertDialog.Action>
                                </AppAlertDialog.ActionBar>
                            </AppAlertDialog.Content>
                        </AppAlertDialog.Root>

                        <!-- MARK: - Floating menu -->
                        <div class="absolute -top-1 -right-1 flex flex-col align-end group">
                            <div class="bg-accent-150 bg-accent-alpha-50 dark:bg-accent-650 dark:bg-accent-alpha-50 backdrop-blur-lg rounded-full py-1 px-1 divide-x-1 *:border-accent-300 text-[11px] text-right flex flex-row overflow-clip group-hover:opacity-0 group-hover:h-0 group-hover:-z-10">
                                <span class="px-1.5 shrink-0 opacity-50">{{ serviceName }}</span>
                                <span class="px-1.5 shrink-0 opacity-50">{{ getDateString(comment.data.timestamp) }}&nbsp; {{ getTimeString(comment.data.timestamp) }}</span>
                            </div>
                            <div class="-my-1.5 text-[13px] flex-row hidden group-hover:flex justify-end">
                                <div class="divide-x-1 *:border-accent-200 shrink-0 backdrop-blur-lg leading-[1] rounded-full text-sm outline-none overflow-hidden">
                                    <!-- <AppTooltip.Root position-area="bottom">
                                        <AppTooltip.Activator>
                                            <button
                                                class="px-[0.9em] py-[0.4em] fill-accent-700 disabled:opacity-50 bg-accent-200 bg-accent-alpha-50 enabled:hover:bg-accent-250 enabled:hover:bg-accent-alpha-70 enabled:active:bg-accent-300 enabled:active:bg-accent-alpha-70 transition duration-200">
                                                <FontAwesome.Ban class="h-4" />
                                            </button>
                                        </AppTooltip.Activator>
                                        <AppTooltip.Content>
                                            <span>{{ $t("events.comments.block") }}</span>
                                        </AppTooltip.Content>
                                    </AppTooltip.Root> -->
                                    <AppTooltip.Root v-if="devMode" position-area="bottom">
                                        <AppTooltip.Activator>
                                            <button
                                                @click="copyCommentJson()"
                                                class="px-[0.9em] py-[0.4em] fill-accent-700 disabled:opacity-50 bg-accent-200 bg-accent-alpha-50 enabled:hover:bg-accent-250 enabled:hover:bg-accent-alpha-70 enabled:active:bg-accent-300 enabled:active:bg-accent-alpha-70 transition duration-200">
                                                <FontAwesome.Code class="h-4" />
                                            </button>
                                        </AppTooltip.Activator>
                                        <AppTooltip.Content>
                                            <span>{{ $t("events.comments.copyCommentJson") }}</span>
                                        </AppTooltip.Content>
                                    </AppTooltip.Root>
                                    <AppTooltip.Root position-area="bottom">
                                        <AppTooltip.Activator>
                                            <button
                                                @click="copyComment()"
                                                class="px-[0.9em] py-[0.4em] fill-accent-700 disabled:opacity-50 bg-accent-200 bg-accent-alpha-50 enabled:hover:bg-accent-250 enabled:hover:bg-accent-alpha-70 enabled:active:bg-accent-300 enabled:active:bg-accent-alpha-70 transition duration-200">
                                                <FontAwesome.Copy class="h-4" />
                                            </button>
                                        </AppTooltip.Activator>
                                        <AppTooltip.Content>
                                            <span>{{ $t("events.comments.copyComment") }}</span>
                                        </AppTooltip.Content>
                                    </AppTooltip.Root>
                                    <AppTooltip.Root v-if="canDeleteComment" position-area="bottom">
                                        <AppTooltip.Activator>
                                            <button
                                                class="px-[0.9em] py-[0.4em] fill-accent-700 disabled:opacity-50 bg-accent-200 bg-accent-alpha-50 enabled:hover:bg-accent-250 enabled:hover:bg-accent-alpha-70 enabled:active:bg-accent-300 enabled:active:bg-accent-alpha-70 transition duration-200"
                                                @click="ev => removeCommentConfirm(ev)">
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
                    </VStack>
                </HStack>
            </div>
        </div>
    </VStack>
</template>
