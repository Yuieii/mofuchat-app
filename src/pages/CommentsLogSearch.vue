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
import DatePicker from '@/components/ui/widgets/DatePicker.vue';
import { MofuComment, MofuEvent } from '@/stores/events';
import { Utils } from '@/utils';
import { computed, reactive, ref, shallowRef, toRaw, watch } from 'vue';
import { useI18n } from 'vue-i18n';

const i18n = useI18n();

watch(() => i18n.locale.value, () => { 
    Backend.window.setTitle("搜尋");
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

const inputClasses = "min-w-0 overflow-x-hidden overflow-y-hidden text-nowrap text-ellipsis px-3 py-1.5 outline-none rounded-lg border text-sm text-accent-selectmenu-text border-accent-selectmenu-border bg-accent-selectmenu-bg backdrop-blur-xl";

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
}
</script>

<template>
    <TitleBar title="搜尋"></TitleBar>

    <HStack grow class="shrink! relative max-w-full min-w-0 min-h-0">
        <VStack grow class="relative max-w-full max-h-full min-w-0 min-h-0">
            <AppSplitter.Root orientation="horizontal">
                <AppSplitter.Panel :min-size="30" :default-size="30" :max-size="50">
                    <VStack grow class="shrink! overflow-y-auto">
                        <VStack :spacing="2" grow class="shrink! p-2 overflow-y-auto">
                            <VStack>
                                <span class="text-accent-700 text-sm ml-3 mb-1">日期範圍</span>
                                <VStack :spacing="1" class="bg-accent-subtle-bg-2 rounded-xl py-2 px-3">
                                    <DatePicker v-model="startDate" />
                                    <span class="self-center rotate-90">～</span>
                                    <DatePicker v-model="endDate" />
                                </VStack>
                            </VStack>
                            <VStack>
                                <span class="text-accent-700 text-sm ml-3 mb-1">服務</span>
                                <AppSelect.Root v-model="filteredService">
                                    <AppSelect.Activator>
                                        <AppSelect.Value v-slot="{ selectedValue }">
                                            {{ $t(`services.platforms.${(selectedValue as ServiceOption).key}`) }}
                                        </AppSelect.Value>
                                        <AppSelect.Placeholder>服務</AppSelect.Placeholder>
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
                                <span class="text-accent-700 text-sm ml-3 mb-1">名稱</span>
                                <input :class="inputClasses" v-model="userNameQuery" placeholder="名稱" />
                            </VStack>
                            <VStack>
                                <span class="text-accent-700 text-sm ml-3 mb-1">使用者 ID</span>
                                <input :class="inputClasses" v-model="userIdQuery" placeholder="使用者 ID" />
                            </VStack>
                            <VStack>
                                <span class="text-accent-700 text-sm ml-3 mb-1">留言</span>
                                <textarea :class="inputClasses" v-model="commentContentQuery" placeholder="留言" />
                            </VStack>
                            
                            <VStack>
                                <span class="text-accent-700 text-sm ml-3 mb-1">排序</span>
                                <AppSelect.Root v-model="sortOption">
                                    <AppSelect.Activator>
                                        <AppSelect.Value v-slot="{ selectedValue }">
                                            {{ $t(`services.sort.${(selectedValue as SortOption).key}`) }}
                                        </AppSelect.Value>
                                        <AppSelect.Placeholder>排序</AppSelect.Placeholder>
                                        <AppSelect.Cue />
                                    </AppSelect.Activator>
                                    <AppSelect.Content>
                                        <AppSelect.Item v-for="sort in orders" :value="sort">
                                            {{ $t(`services.sort.${sort.key}`) }}
                                        </AppSelect.Item>
                                    </AppSelect.Content>
                                </AppSelect.Root>
                            </VStack>
                        </VStack>
                        <HStack class="p-2">
                            <Button class="grow inline-flex py-2! items-center justify-center" @click="startQuery()">搜尋</Button>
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