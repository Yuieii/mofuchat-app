import { ComponentProps } from '@/types';
import { Component, defineComponent, h, SetupContext } from 'vue';
import { I18nT, TranslationProps } from 'vue-i18n';
import HStack from './ui/view/HStack.vue';

type Props<T extends string | Component> = Omit<TranslationProps, "tag"> & {
    tag?: T
} & ComponentProps<T>;

export default defineComponent(
    <T extends string | Component,>(props: Props<T>, { attrs, slots }: SetupContext) => {
        // @ts-ignore
        const childProps: TranslationProps = { ...attrs, ...props };
        return () => h(I18nT, childProps, () => slots.default?.())
    },
    {
        props: ["tag", "keypath"],
        inheritAttrs: false,
    }
);

// </script>

// <template>
//     <I18nT :keypath="props.keypath" :tag="props.tag" :locale="props.locale" v-bind="$attrs">
//         <slot />
//     </I18nT>
// </template>