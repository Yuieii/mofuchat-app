<script setup lang="ts">
import { createCalendar } from "@vuetify/v0";
import { V0PlainDateAdapter } from "@vuetify/v0";
import HStack from "../view/HStack.vue";
import { FontAwesome } from "../icons";
import { AppPopover } from "../popover";
import { computed } from "vue";
import VStack from "../view/VStack.vue";
import Spacer from "../view/Spacer.vue";
import CommonInputContainer from "./CommonInputContainer.vue";

const modelValue = defineModel<Date>();

const calendar = createCalendar({
    adapter: new V0PlainDateAdapter(),
    min: "2020-01-01",
    mode: "single",
    mandatory: true,
});

calendar.selectToday();

const weekdays = computed(() => [
    "sun", "mon", "tue", "wed", "thu", "fri", "sat"
].map(k => `components.datePicker.weekdays.${k}`));

const month = calendar.month;
const weeks = computed(() => month.value.weeks);

if (modelValue.value) {
    const iso = new Date(modelValue.value.valueOf() - modelValue.value.getTimezoneOffset() * 60 * 1000).toISOString();
    const newIso = iso.split("T")[0];
    selectDay(newIso);
} else {
    calendar.selectToday();
}

function selectDay(iso: string) {
    modelValue.value = new Date(iso);
    calendar.select(iso);
}
</script>

<template>
    <CommonInputContainer>
        <HStack alignment="center" class="px-3 py-1.5">
            <span class="grow">{{ calendar.value.value?.toString() }}</span>
            <AppPopover.Root>
                <AppPopover.Activator>
                    <div class="-m-2 -mr-3 p-2 hover:bg-accent-500 hover:bg-accent-alpha-20 transition cursor-pointer">
                        <FontAwesome.CalendarDay class="w-4" />
                    </div>
                </AppPopover.Activator>
                <AppPopover.Content position-area="bottom">
                    <VStack>
                        <HStack alignment="center" class="bg-accent-500 text-white fill-white">
                            <button :disabled="calendar.isFirst.value" @click="calendar.step(-12)" class="px-3 py-2 disabled:opacity-50 enabled:cursor-pointer transition enabled:hover:bg-accent-700 enabled:hover:bg-accent-alpha-30">
                                <FontAwesome.AnglesLeft class="w-5" />
                            </button>
                            <button :disabled="calendar.isFirst.value" @click="calendar.prev()" class="px-3 py-2 disabled:opacity-50 enabled:cursor-pointer transition enabled:hover:bg-accent-700 enabled:hover:bg-accent-alpha-30">
                                <FontAwesome.ChevronLeft class="w-5" />
                            </button>
                            <Spacer />
                            <div>{{ month.anchor }}</div>
                            <Spacer />
                            <button :disabled="calendar.isLast.value" @click="calendar.next()" class="px-3 py-2 disabled:opacity-50 enabled:cursor-pointer transition enabled:hover:bg-accent-700 enabled:hover:bg-accent-alpha-30">
                                <FontAwesome.ChevronRight class="w-5" />
                            </button>
                            <button :disabled="calendar.isLast.value" @click="calendar.step(12)" class="px-3 py-2 disabled:opacity-50 enabled:cursor-pointer transition enabled:hover:bg-accent-700 enabled:hover:bg-accent-alpha-30">
                                <FontAwesome.AnglesRight class="w-5" />
                            </button>
                        </HStack>
                        <div class="grid grid-cols-7 gap-2">
                            <div class="grid grid-cols-subgrid col-span-7 bg-accent-subtle-bg-2 px-2">
                                <VStack alignment="center" class="text-xs text-accent-700 dark:text-accent-200 py-1" v-for="weekday in weekdays">
                                    {{ $t(weekday) }}
                                </VStack>
                            </div>
                        </div>
                        <div class="grid grid-cols-7 gap-2 p-2">
                            <div v-for="week in weeks" class="grid grid-cols-subgrid col-span-7">
                                <div v-for="day in week">
                                    <button 
                                        :disabled="day.outside" 
                                        class="flex flex-col items-center justify-center rounded-full size-8 text-xs enabled:cursor-pointer disabled:opacity-30 enabled:hover:scale-[1.05] transition"
                                        :class="[
                                            ...(day.selected ? ['bg-accent-600', 'dark:bg-accent-100', 'text-white', 'dark:text-accent-500'] :
                                                day.today ? ['bg-accent-500', 'bg-accent-alpha-40', 'text-accent-600', 'dark:text-accent-200'] : ['bg-accent-subtle-bg-2', 'text-accent-600', 'dark:text-accent-200'])
                                        ]"
                                        @click="selectDay(day.iso)">
                                        {{ day.day }}
                                    </button>
                                </div>
                            </div>
                        </div>
                    </VStack>
                </AppPopover.Content>
            </AppPopover.Root>
        </HStack>
    </CommonInputContainer>
</template>