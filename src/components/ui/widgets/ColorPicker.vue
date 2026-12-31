<script setup lang="ts">
import { Utils } from "@/utils.ts";
import { RGBColor } from "@/stores/config.ts";

import { computed, onMounted, onUnmounted, reactive, Ref, ref, toRef, useTemplateRef, watch } from "vue";
import Button from "./Button.vue";
import ColorSlider from "./ColorSlider.vue";
import { isNull } from "@vuetify/v0";
import NumberInput from "./NumberInput.vue";
import VStack from "../view/VStack.vue";
import HStack from "../view/HStack.vue";
import Switch from "./Switch.vue";
import { AppPopover } from "../popover/index.ts";
import { useDebouncedComputed } from "@/composables/index.ts";

const extModel = defineModel<RGBColor>();

watch(() => extModel.value, () => {
    if (updatingModel) return;

    const { r, g, b } = extModel?.value ?? { r: 0, g: 0, b: 0 };
    const [h, s, v] = Utils.rgbToHsv(r, g, b);

    rgb.r[0] = r;
    rgb.g[0] = g;
    rgb.b[0] = b;
    hsv.h[0] = Math.round(h * 360);
    hsv.s[0] = Math.round(s * 100);
    hsv.v[0] = Math.round(v * 100);
});

const extModelDebounce = useDebouncedComputed({
    get: () => extModel.value,
    set: v => extModel.value = v,
}, 500);

watch(() => extModel.value, () => { 
    console.log(extModel.value);
});

type ColorKind = "hsv" | "rgb";

const emit = defineEmits<{
    (e: "commit"): void;
    (e: "change", color: RGBColor): void;
}>();

interface SliderSpecification { 
    id: string;
    label: string;
    min: number;
    max: number;
    step?: number;
    valuePrefix?: string;
    valueSuffix?: string;
}

interface SliderSpecifications { 
    rgb: SliderSpecification[];
    hsv: SliderSpecification[];
}

const specs: SliderSpecifications = {
    rgb: [
        { id: "r", label: "red", min: 0, max: 255, step: 1 },
        { id: "g", label: "green", min: 0, max: 255, step: 1 },
        { id: "b", label: "blue", min: 0, max: 255, step: 1 },
    ],
    hsv: [
        { id: "h", label: "hue", min: 0, max: 360, valueSuffix: "º" },
        { id: "s", label: "saturation", min: 0, max: 100, valueSuffix: "%" },
        { id: "v", label: "value", min: 0, max: 100, valueSuffix: "%" },
    ],
};

const rgb = reactive({ r: [extModel.value?.r ?? 0], g: [extModel.value?.g ?? 0], b: [extModel.value?.b ?? 0] });
const hsv = reactive((() => { 
    const { r, g, b } = extModel.value ?? { r: 0, g: 0, b: 0 };
    const [h, s, v] = Utils.rgbToHsv(r, g, b);
    return {
        h: [h * 360],
        s: [s * 100],
        v: [v * 100]
    };
})());

const models = {
    r: computed(() => {
        if (currentColorMode.value === "rgb") {
            return rgb.r;
        }
        return [Math.round(Utils.hsvToRgb(hsv.h[0] / 360, hsv.s[0] / 100, hsv.v[0] / 100)[0])];
    }),
    g: computed(() => {
        if (currentColorMode.value === "rgb") {
            return rgb.g;
        }
        return [Math.round(Utils.hsvToRgb(hsv.h[0] / 360, hsv.s[0] / 100, hsv.v[0] / 100)[1])];
    }),
    b: computed(() => {
        if (currentColorMode.value === "rgb") {
            return rgb.b;
        }
        return [Math.round(Utils.hsvToRgb(hsv.h[0] / 360, hsv.s[0] / 100, hsv.v[0] / 100)[2])];
    }),
    h: computed(() => {
        if (currentColorMode.value === "hsv") {
            return hsv.h;
        }
        return [Math.round(Utils.rgbToHsv(rgb.r[0], rgb.g[0], rgb.b[0])[0] * 360)];
    }),
    s: computed(() => {
        if (currentColorMode.value === "hsv") {
            return hsv.s;
        }
        return [Math.round(Utils.rgbToHsv(rgb.r[0], rgb.g[0], rgb.b[0])[1] * 100)];
    }),
    v: computed(() => {
        if (currentColorMode.value === "hsv") {
            return hsv.v;
        }
        return [Math.round(Utils.rgbToHsv(rgb.r[0], rgb.g[0], rgb.b[0])[2] * 100)];
    }),
};

const currentColorMode = ref<ColorKind>("rgb");

const preview = useTemplateRef<HTMLElement>("preview");
const picker = useTemplateRef<HTMLElement>("picker");
const hueRing = useTemplateRef<HTMLElement>("hueRing");
const huePicker = useTemplateRef<HTMLElement>("huePicker");
const hexElement = useTemplateRef<HTMLInputElement>("hexEl");
const sliderAreaElement = useTemplateRef<HTMLInputElement>("sliderArea");

const hexRef = toRef(() => getHex());
const hexInputRef = ref(getHex());

watch(() => hexRef.value, value => { 
    const hexElem = hexElement.value;
    if (!hexElem) return;

    if (document.activeElement === hexElem) return;

    hexInputRef.value = value;
}, {
    immediate: true
});

function getHex() {
    const r = models.r.value;
    const g = models.g.value;
    const b = models.b.value;
    return "#" + [r, g, b].map(c => c[0].toString(16).padStart(2, "0")).join("");
}

function setHex() {
    let input = hexInputRef.value;
    if (!input.startsWith("#")) {
        hexInputRef.value = "#" + input;
        input = "#" + input;
    }

    const match = input.match(/^#((?:[0-9a-fA-F]{3}){1,2})/);
    if (match) {
        const hex = match[1];

        if (hex.length === 3) {
            const r0 = parseInt(hex[0], 16);    
            const g0 = parseInt(hex[1], 16);    
            const b0 = parseInt(hex[2], 16);    

            const r = r0 * 16 + r0;
            const g = g0 * 16 + g0;
            const b = b0 * 16 + b0;

            setCurrentColorMode("rgb");
            rgb.r[0] = r;
            rgb.g[0] = g;
            rgb.b[0] = b;
        } else {
            const r = parseInt(hex.substring(0, 2), 16);
            const g = parseInt(hex.substring(2, 4), 16);
            const b = parseInt(hex.substring(4, 6), 16);

            setCurrentColorMode("rgb");
            rgb.r[0] = r;
            rgb.g[0] = g;
            rgb.b[0] = b;
        }
    }
}

function invalidateNonHex() {
    const input = hexInputRef.value;
    const match = input.match(/^#([0-9a-f]{6})/);
    if (!match) {
        const hexR = models.r.value[0].toString(16).padStart(2, "0");
        const hexG = models.g.value[0].toString(16).padStart(2, "0");
        const hexB = models.b.value[0].toString(16).padStart(2, "0");
        hexInputRef.value = `#${hexR}${hexG}${hexB}`;
    }
}

function setCurrentColorMode(mode: ColorKind) { 
    switch (mode) {
        case "rgb":
            rgb.r = models.r.value;
            rgb.g = models.g.value;
            rgb.b = models.b.value;
            break;

        case "hsv":
            hsv.h = models.h.value;
            hsv.s = models.s.value;
            hsv.v = models.v.value;
            break;
    }

    currentColorMode.value = mode;
}

setCurrentColorMode("hsv");

function model(slider: SliderSpecification): Ref<[number]> {
    // @ts-ignore
    return models[slider.id];
}

watch(rgb, n => { 
    const { r, g, b } = collectColor();
    emit("change", { r, g, b });
    updateModel();
});

watch(hsv, n => { 
    const { r, g, b } = collectColor();
    emit("change", { r, g, b });
    updateModel();
});

function collectColor() {
    return {
        r: models.r.value[0],
        g: models.g.value[0],
        b: models.b.value[0],
        h: models.h.value[0],
        s: models.s.value[0],
        l: models.v.value[0],
    };
}

const hueAlwaysVisible = ref(true);

function getGradient(slider: SliderSpecification): string { 
    switch (slider.id) {
        case "h":
            const stops = <string[]>[];
            const stopsCount = 16;
            for (let i = 0; i <= stopsCount; i++) { 
                const deg = i / stopsCount * 360;
                const color = Utils.hsvToRgb(
                    deg / 360,
                    (hueAlwaysVisible.value ? 100 : models.s.value[0]) / 100,
                    (hueAlwaysVisible.value ? 100 : models.v.value[0]) / 100
                );
                stops.push(`rgb(${color[0]} ${color[1]} ${color[2]})`);
            }

            const joined = stops.join(", ");
            return `linear-gradient(to right, ${joined})`;
        case "s": {
            const fromColor = Utils.hsvToRgb(models.h.value[0] / 360, 0, models.v.value[0] / 100);
            const toColor = Utils.hsvToRgb(models.h.value[0] / 360, 1, models.v.value[0] / 100);
            return `linear-gradient(to right, rgb(${fromColor[0]} ${fromColor[1]} ${fromColor[2]}), rgb(${toColor[0]} ${toColor[1]} ${toColor[2]}))`;
        }
        case "v": {
            const fromColor = Utils.hsvToRgb(models.h.value[0] / 360, models.s.value[0] / 100, 0);
            const toColor = Utils.hsvToRgb(models.h.value[0] / 360, models.s.value[0] / 100, 1);
            return `linear-gradient(to right, rgb(${fromColor[0]} ${fromColor[1]} ${fromColor[2]}%), rgb(${toColor[0]} ${toColor[1]} ${toColor[2]}))`;
        }
        case "r":
            return `linear-gradient(to right, rgb(0 ${models.g.value[0]} ${models.b.value[0]}), rgb(255 ${models.g.value[0]} ${models.b.value[0]}))`;
        case "g":
            return `linear-gradient(to right, rgb(${models.r.value[0]} 0 ${models.b.value[0]}), rgb(${models.r.value[0]} 255 ${models.b.value[0]}))`;
        case "b":
            return `linear-gradient(to right, rgb(${models.r.value[0]} ${models.g.value[0]} 0), rgb(${models.r.value[0]} ${models.g.value[0]} 255))`;
    }

    return "#000";
}

function getThumbColor(slider: SliderSpecification): string { 
    if (hueAlwaysVisible.value && slider.id === "h") {
        return `hsl(${models.h.value[0]}deg 100% 50%)`;
    }
    return `rgb(${models.r.value[0]} ${models.g.value[0]} ${models.b.value[0]})`;
}

function getPreviewStyle() {
    return {
        "--mf-hue": models.h.value[0] + "deg"
    }
}

function getHuePickerStyle() {
    const outer = hueRing.value;
    const point = huePicker.value;
    if (isNull(outer) || isNull(point)) return undefined;
 
    const deg = -models.h.value[0] + 150;
    const size = 169.7;
    const x = size / 2 + Math.cos(deg / 180 * Math.PI) * (size + 22) / 2;
    const y = size / 2 - Math.sin(deg / 180 * Math.PI) * (size + 22) / 2;
    
    return {
        left: `${x}px`,
        top: `${y}px`,
        transform: `rotate(${models.h.value[0] - 60}deg)`
    }
}

function getPickerStyle() {
    const outer = preview.value;
    const point = picker.value;
    if (isNull(outer) || isNull(point)) return undefined;

    const size = 120;
    
    return {
        left: `${models.s.value[0] / 100 * size}px`,
        top: `${(1 - models.v.value[0] / 100) * size}px`,
    }
}

function handlePickerMouseMove(event: MouseEvent) { 
    const outer = preview.value;
    const point = picker.value;
    if (isNull(outer) || isNull(point)) return undefined;
    
    if ((event.buttons & 1) === 1) {
        const rect = outer.getBoundingClientRect();

        function clamp01(n: number) {
            return n > 1 ? 1 : n < 0 ? 0 : n; 
        }

        const h = models.h.value[0];
        const s = clamp01((event.clientX - rect.x) / rect.width);
        const l = clamp01(1 - ((event.clientY - rect.y) / rect.height));

        const [r, g, b] = Utils.hsvToRgb(h / 360, s, l);

        rgb.r[0] = Math.round(r);
        rgb.g[0] = Math.round(g);
        rgb.b[0] = Math.round(b);

        hsv.h[0] = Math.round(h);
        hsv.s[0] = Math.round(s * 100);
        hsv.v[0] = Math.round(l * 100);
    }
}

let updatingModel = false;
let updateModelTimeout: number | undefined = undefined;

function onStartUserInteract() {
    updatingModel = true;
}

function onStopUserInteract() {
    clearTimeout(updateModelTimeout);
    setTimeout(() => {
        updatingModel = false;
    }, 2000);
}

function updateModel() {
    const { r, g, b } = collectColor();
    extModelDebounce.value = { r, g, b };
}

function handlePickerMouseUp(event: MouseEvent) {
    window.removeEventListener("mousemove", handlePickerMouseMove);
    emit("commit");
    onStopUserInteract();
}

function handlePickerMouseOut(event: MouseEvent) {
    document.body.removeEventListener("mousemove", handlePickerMouseMove);
}

function handlePickerMouseDown(event: MouseEvent) {
    const outer = preview.value;
    if (isNull(outer)) return undefined;
    
    onStartUserInteract();
    setCurrentColorMode("hsv");

    const rect = outer.getBoundingClientRect();

    const x = (event.clientX - rect.x) / rect.width;
    const y = 1 - ((event.clientY - rect.y) / rect.height);
    if (!(0 <= x && x <= 1 && 0 <= y && y <= 1)) {
        return;
    }
    
    handlePickerMouseMove(event);

    window.addEventListener("mousemove", handlePickerMouseMove);
    window.addEventListener("mouseup", handlePickerMouseUp);
    // document.addEventListener("mouseleave", handlePickerMouseOut);
}

function handleHuePickerMouseUp(event: MouseEvent) {
    window.removeEventListener("mousemove", handleHuePickerMouseMove);
    emit("commit");
    onStopUserInteract();
}

function handleHuePickerMouseOut(event: MouseEvent) {
    document.body.removeEventListener("mousemove", handleHuePickerMouseMove);
}

function handleHuePickerMouseDown(event: MouseEvent) {
    const outer = preview.value;
    if (isNull(outer)) return undefined;

    onStartUserInteract();
    setCurrentColorMode("hsv");

    const rect = outer.getBoundingClientRect();

    const x = (event.clientX - rect.x) / rect.width;
    const y = 1 - ((event.clientY - rect.y) / rect.height);
    if (0 <= x && x <= 1 && 0 <= y && y <= 1) {
        return;
    }

    handleHuePickerMouseMove(event);

    window.addEventListener("mousemove", handleHuePickerMouseMove);
    window.addEventListener("mouseup", handleHuePickerMouseUp);
    // document.addEventListener("mouseleave", handleHuePickerMouseOut);
}

function handleHuePickerMouseMove(event: MouseEvent) { 
    const outer = hueRing.value;
    const point = huePicker.value;
    if (isNull(outer) || isNull(point)) return undefined;

    if ((event.buttons & 1) === 1) {
        const rect = outer.getBoundingClientRect();

        function clamp01(n: number) {
            return n > 1 ? 1 : n < 0 ? 0 : n; 
        }

        const x = -(((event.clientX - rect.x) / rect.width) - 0.5);
        const y = -(((event.clientY - rect.y) / rect.height) - 0.5);
        const deg = (() => {
            let deg = Math.atan2(y, x) / Math.PI * 180 - 30;
            while (deg < 0) deg += 360;
            return deg;
        })();

        const h = deg / 360;
        const s = models.s.value[0] / 100;
        const l = models.v.value[0] / 100;

        const [r, g, b] = Utils.hsvToRgb(h, s, l);

        rgb.r[0] = Math.round(r);
        rgb.g[0] = Math.round(g);
        rgb.b[0] = Math.round(b);

        hsv.h[0] = Math.round(h * 360);
        hsv.s[0] = Math.round(s * 100);
        hsv.v[0] = Math.round(l * 100);
    }
}

function handleSliderAreaMouseDown(event: MouseEvent) {
    onStartUserInteract();
}

function handleSliderAreaMouseUp(event: MouseEvent) {
    onStopUserInteract();
}

onMounted(() => { 
    const outer = preview.value;
    const point = picker.value;
    if (isNull(outer) || isNull(point)) return;

    const ring = hueRing.value;
    const hueP = huePicker.value;
    if (isNull(ring) || isNull(hueP)) return;

    const sliderArea = sliderAreaElement.value;
    if (isNull(sliderArea)) return;

    outer.addEventListener("mousedown", handlePickerMouseDown);
    ring.addEventListener("mousedown", handleHuePickerMouseDown);
    sliderArea.addEventListener("mousedown", handleSliderAreaMouseDown);
});

onUnmounted(() => {
    window.removeEventListener("mousemove", handlePickerMouseMove);
    window.removeEventListener("mouseup", handlePickerMouseUp);
    document.removeEventListener("mouseleave", handlePickerMouseOut);

    window.removeEventListener("mousemove", handleHuePickerMouseMove);
    window.removeEventListener("mouseup", handleHuePickerMouseUp);
    document.removeEventListener("mouseleave", handleHuePickerMouseOut);
    
    window.removeEventListener("mouseup", handleSliderAreaMouseUp);

    const outer = preview.value;
    const point = picker.value;
    if (isNull(outer) || isNull(point)) return;
    outer.removeEventListener("mousedown", handlePickerMouseDown);

    const ring = hueRing.value;
    const hueP = huePicker.value;
    if (isNull(ring) || isNull(hueP)) return;
    ring.removeEventListener("mousedown", handleHuePickerMouseDown);

    const sliderArea = sliderAreaElement.value;
    if (isNull(sliderArea)) return;
    sliderArea.removeEventListener("mousedown", handleSliderAreaMouseDown);
});
</script>

<style lang="scss" scoped>
.mf-color-picker-slice {
    --mf-hue: 0deg;

    background: 
        linear-gradient(to bottom, transparent, black),
        linear-gradient(to right in hsl, hsl(var(--mf-hue) 0% 100%), hsl(var(--mf-hue) 100% 50%));
}

.mf-hue-picker {
    position: relative;
    background-clip: padding-box;
    border-radius: calc(infinity * 1em);
    box-sizing: content-box;
    border: 1.5em solid transparent;
    box-shadow: inset 0 0 0.2em hsla(var(--mofu-accent-color-h) var(--mofu-accent-color-s) 50% / 50%);

    &:before {
        content: "";
        z-index: -1;
        position: absolute;
        inset: -1.5em;
        border-radius: calc(infinity * 1em);
        background: conic-gradient(from -60deg in hsl,
            hsl(0deg 100% 50%),
            hsl(30deg 100% 50%),
            hsl(60deg 100% 50%),
            hsl(90deg 100% 50%),
            hsl(120deg 100% 50%),
            hsl(150deg 100% 50%),
            hsl(180deg 100% 50%),
            hsl(210deg 100% 50%),
            hsl(240deg 100% 50%),
            hsl(270deg 100% 50%),
            hsl(300deg 100% 50%),
            hsl(330deg 100% 50%),
            hsl(360deg 100% 50%),
        );
        filter: drop-shadow(0 0 0.2em hsla(var(--mofu-accent-color-h) var(--mofu-accent-color-s) 50% / 50%));
    }
}
</style>

<template>
    <AppPopover.Root>
        <AppPopover.Activator ref="activator" class="inline-flex group outline-none" :class="$attrs.class" :style="$attrs.style">
            <slot :hex="getHex()">
                <span class="rounded-sm aspect-square size-5 hover:scale-[1.1] transition cursor-pointer group-focus:outline-2 outline-offset-2 outline-accent-300/50" :style="{ background: getHex() }"></span>
            </slot>
        </AppPopover.Activator>

        <AppPopover.Content class="rounded-3xl!">
            <VStack>
                <HStack>
                    <div ref="hueRing" class="mf-hue-picker w-[169.7px] h-[169.7px] flex items-center justify-center rounded-full m-5 bg-overlay-bg-1">
                        <div ref="huePicker" class="z-2 absolute -translate-x-1/2 -translate-y-1/2 w-2.5 h-[1.5em] border-2 border-black outline-2 outline-white" :style="getHuePickerStyle()"></div>
                        <div ref="preview" class="mf-color-picker-slice relative w-[120px] h-[120px]" :style="getPreviewStyle()">
                            <div ref="picker" class="z-2 absolute -translate-x-1/2 -translate-y-1/2 w-5 h-5 border-2 border-black outline-3 outline-white rounded-full" :style="getPickerStyle()"></div>
                        </div>
                    </div>

                    <VStack class="text-sm px-3 py-2 gap-2">
                        <VStack>
                            <span class="text-app-text">HSV</span>
                            <span class="select-text w-36 text-app-text-muted">{{ models.h.value[0] }}º, {{ models.s.value[0] }}%, {{ models.v.value[0] }}%</span>
                        </VStack>
                        <VStack>
                            <span class="text-app-text">RGB</span>
                            <input ref="hexEl" maxlength="7" class="transition-[outline-color] outline-accent-500/0 rounded-xs outline-0 focus:outline-2 focus:outline-accent-500/20 -mx-2 px-2 -my-1 py-1 text-app-text-muted" @input="setHex()" @change="invalidateNonHex()" v-model="hexInputRef" />
                        </VStack>
                    </VStack>
                </HStack>

                <VStack class="bg-overlay-bg-2">
                    <div class="flex flex-row justify-center gap-2 p-2">
                        <Button @click="setCurrentColorMode('hsv')" :disabled="currentColorMode == 'hsv'" class="text-xs">HSV</Button>
                        <Button @click="setCurrentColorMode('rgb')" :disabled="currentColorMode == 'rgb'" class="text-xs">RGB</Button>
                    </div>

                    <div ref="sliderArea" class="flex flex-col gap-1 bg-surface-bg-2 m-3 mt-0 px-0 pt-2 pb-2 rounded-xl">
                        <div class="flex flex-col" v-for="slider in specs[currentColorMode]" :key="slider.id">
                            <div class="flex flex-row mx-3 text-app-subtext text-sm justify-between">
                                <span class="inline-flex flex-row gap-2 items-center">
                                    {{ $t(`components.colorPicker.sliders.${slider.label}`) }}
                                    <Switch v-if="slider.id === 'h'" v-model="hueAlwaysVisible" />
                                </span>
                                <span>
                                    {{ slider.valuePrefix ?? "" }}
                                    <NumberInput :min="slider.min" :max="slider.max" v-model="model(slider).value[0]" />
                                    {{ slider.valueSuffix ?? "" }}
                                </span>
                            </div>
                            <ColorSlider 
                                :min="slider.min" :max="slider.max" v-model="model(slider).value[0]" 
                                :gradient="getGradient(slider)" :thumb-color="getThumbColor(slider)"
                                @commit="emit('commit')" />
                        </div>
                    </div>
                </VStack>
            </VStack>        
        </AppPopover.Content>
    </AppPopover.Root>
    
</template>