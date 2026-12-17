<script setup lang="ts">
import { Backend, Commands } from '@/backend';
import { CommentQuery, CommentQueryResponse } from '@/backend/common';
import EventsView from '@/components/EventsView.vue';
import TitleBar from '@/components/TitleBar.vue';
import { AppSelect } from '@/components/ui/select';
import SettingsGroup from '@/components/ui/settings/SettingsGroup.vue';
import { AppSplitter } from '@/components/ui/splitter';
import HStack from '@/components/ui/view/HStack.vue';
import VStack from '@/components/ui/view/VStack.vue';
import Button from '@/components/ui/widgets/Button.vue';
import CommonInputContainer from '@/components/ui/widgets/CommonInputContainer.vue';
import DatePicker from '@/components/ui/widgets/DatePicker.vue';
import { MofuComment, MofuEvent } from '@/stores/events';
import { useToasts } from '@/toast';
import { Utils } from '@/utils';
import { computed, onMounted, reactive, ref, shallowRef, toRaw, watch } from 'vue';
import { useI18n } from 'vue-i18n';

const { notifyPill } = useToasts();

const i18n = useI18n();

watch(() => i18n.locale.value, () => { 
    Backend.window.setTitle(i18n.t("general.actions.search"));
}, {
    immediate: true
});

interface ServiceOption {
    prefix: string;
    key: string;
};

interface SortOption {
    sort: "ASC" | "DESC";
    key: string;
}

const services = [
    { prefix: "%", key: "any" },
    { prefix: "yt-", key: "youtube" },
    { prefix: "tw-", key: "twitch" }
] as ServiceOption[];

const orders = [
    { sort: "DESC", key: "desc" },
    { sort: "ASC", key: "asc" },
] as SortOption[];

const inputClasses = "px-3 py-1.5 outline-none";

const events = reactive<(MofuEvent & { key: string })[]>([]);

const renderedEvents = computed(() => {
    const arr = events.map(e => toRaw(e));
    return arr;
});

const filteredService = ref<ServiceOption>(services[0]);
const userNameQuery = ref("");
const userIdQuery = ref("");
const commentContentQuery = ref("");
const startDate = ref(new Date());
const endDate = ref(new Date());
const sortOption = ref<SortOption>(orders[0]);

function buildQuery(): CommentQuery {
    const servicePrefix = filteredService.value?.prefix ?? "%";
    const startTimestamp = new Date(startDate.value.toISOString().replace(/Z$/, "")).toISOString();
    const endTimestamp = new Date(new Date(endDate.value.toISOString().replace(/Z$/, "")).valueOf() + 1000 * 60 * 60 * 24 - 1).toISOString();

    console.log(userIdQuery.value);

    return {
        idPattern: `${servicePrefix}%`,
        userIdPattern: `%${userIdQuery.value}%`,
        displayNamePattern: `%${userNameQuery.value}%`,
        commentPattern: `%${commentContentQuery.value}%`,
        startTimestamp,
        endTimestamp,
        order: sortOption.value.sort,
    };
}

let isCurrentQuerying = false;

const noSpinner = ref(false);

function convert(response: CommentQueryResponse): MofuComment {
    const comment = JSON.parse(response.comment) as MofuComment;
    if (typeof comment.data.renderers === "undefined") {
        comment.data.notificationRenderers = [
            {
                type: "onecommeNotice"
            }
        ];
    }

    return comment;
}

async function queryMore() {
    if (isCurrentQuerying) return;
    isCurrentQuerying = true;

    try {
        const query = buildQuery();
        const lastComment = events[events.length - 1].data as MofuComment;
        const lastTimestamp = new Date(new Date(lastComment.data.timestamp).valueOf() + (query.order === "DESC" ? -1 : 1)).toISOString();
        const result = await Commands.queryComments({
            ...query,
            startTimestamp: query.order === "ASC" ? lastTimestamp : query.startTimestamp,
            endTimestamp: query.order === "DESC" ? lastTimestamp : query.endTimestamp,
        });

        noSpinner.value = result.length === 0;

        const converted = result.map(response => {
            return {
                event: "commentCreated",
                data: convert(response),
                key: crypto.randomUUID()
            } as (MofuEvent & { key: string });
        });

        events.push(...converted);
    } finally {
        isCurrentQuerying = false;
    }
}

async function startQuery() {
    const result = await Commands.queryComments(buildQuery());

    const converted = result.map(response => {
        return {
            event: "commentCreated",
            data: convert(response),
            key: crypto.randomUUID()
        } as (MofuEvent & { key: string });
    });

    events.splice(0, events.length);
    events.push(...converted);

    if (result.length === 0) {
        notifyPill("沒有符合條件的留言", {
            id: "pill-comment-log-no-matching-comments",
            variant: "error",
        });
    }
}

onMounted(async () => {
    Commands.selfWindowAppear();
});
</script>

<template>
    <TitleBar :title="$t('general.actions.search')" />

    <HStack grow class="shrink! relative max-w-full min-w-0 min-h-0">
        <VStack grow class="relative max-w-full max-h-full min-w-0 min-h-0">
            <AppSplitter.Root orientation="horizontal">
                <AppSplitter.Panel :min-size="30" :default-size="30" :max-size="50">
                    <VStack grow class="shrink! overflow-y-auto bg-accent-subtle-bg-1">
                        <VStack :spacing="2" grow class="shrink! p-2 overflow-y-auto">
                            <VStack>
                                <span class="text-accent-700 dark:text-accent-200 text-sm ml-3 mb-1">{{ $t("commentLog.search.dateRange") }}</span>
                                <VStack :spacing="1" class="bg-accent-subtle-bg-2 rounded-xl py-2 px-3">
                                    <DatePicker v-model="startDate" />
                                    <span class="text-accent-700 dark:text-accent-200 self-center rotate-90">～</span>
                                    <DatePicker v-model="endDate" />
                                </VStack>
                            </VStack>
                            <VStack>
                                <span class="text-accent-700 dark:text-accent-200 text-sm ml-3 mb-1">{{ $t("commentLog.search.service") }}</span>
                                <AppSelect.Root v-model="filteredService">
                                    <AppSelect.Activator>
                                        <AppSelect.Value v-slot="{ selectedValue }">
                                            {{ $t(`services.platforms.${(selectedValue as ServiceOption).key}`) }}
                                        </AppSelect.Value>
                                        <AppSelect.Placeholder>{{ $t("commentLog.search.service") }}</AppSelect.Placeholder>
                                        <AppSelect.Cue />
                                    </AppSelect.Activator>
                                    <AppSelect.Content>
                                        <AppSelect.Item v-for="service in services" :value="service">
                                            {{ $t(`services.platforms.${service.key}`) }}
                                        </AppSelect.Item>
                                    </AppSelect.Content>
                                </AppSelect.Root>
                            </VStack>

                            <VStack>
                                <span class="text-accent-700 dark:text-accent-200 text-sm ml-3 mb-1">{{ $t("commentLog.search.name") }}</span>
                                <CommonInputContainer>
                                    <input :class="inputClasses" v-model="userNameQuery" :placeholder="$t('commentLog.search.name')" />
                                </CommonInputContainer>
                            </VStack>
                            <VStack>
                                <span class="text-accent-700 dark:text-accent-200 text-sm ml-3 mb-1">{{ $t("commentLog.search.userId") }}</span>
                                <CommonInputContainer>
                                    <input :class="inputClasses" v-model="userIdQuery" :placeholder="$t('commentLog.search.userId')" />
                                </CommonInputContainer>
                            </VStack>
                            <VStack>
                                <span class="text-accent-700 dark:text-accent-200 text-sm ml-3 mb-1">{{ $t("commentLog.search.comment") }}</span>
                                <CommonInputContainer>
                                    <textarea :class="inputClasses" v-model="commentContentQuery" :placeholder="$t('commentLog.search.comment')" />
                                </CommonInputContainer>
                            </VStack>
                            
                            <VStack>
                                <span class="text-accent-700 dark:text-accent-200 text-sm ml-3 mb-1">{{ $t("commentLog.search.sort") }}</span>
                                <AppSelect.Root v-model="sortOption">
                                    <AppSelect.Activator>
                                        <AppSelect.Value v-slot="{ selectedValue }">
                                            {{ $t(`commentLog.search.sortOptions.${(selectedValue as SortOption).key}`) }}
                                        </AppSelect.Value>
                                        <AppSelect.Placeholder>{{ $t("commentLog.search.sort") }}</AppSelect.Placeholder>
                                        <AppSelect.Cue />
                                    </AppSelect.Activator>
                                    <AppSelect.Content>
                                        <AppSelect.Item v-for="sort in orders" :value="sort">
                                            {{ $t(`commentLog.search.sortOptions.${sort.key}`) }}
                                        </AppSelect.Item>
                                    </AppSelect.Content>
                                </AppSelect.Root>
                            </VStack>
                        </VStack>
                        <HStack class="p-2">
                            <Button class="grow inline-flex py-2! items-center justify-center" @click="startQuery()">{{ $t("general.actions.search") }}</Button>
                        </HStack>
                    </VStack>
                </AppSplitter.Panel>
                <AppSplitter.Handle />
                <AppSplitter.Panel :min-size="30" :default-size="70">
                    <VStack grow class="shrink! overflow-y-auto">
                        <EventsView :items="renderedEvents" :no-spinner :can-delete-comment="false" @bottom="queryMore()" />
                    </VStack>
                </AppSplitter.Panel>
            </AppSplitter.Root>
        </VStack>
    </HStack>
</template>