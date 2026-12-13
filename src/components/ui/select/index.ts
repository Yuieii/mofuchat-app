import { Select } from "@vuetify/v0";
import AppSelectActivator from "./AppSelectActivator.vue";
import AppSelectContent from "./AppSelectContent.vue";
import AppSelectItem from "./AppSelectItem.vue";
import AppSelectCue from "./AppSelectCue.vue";
import AppSelectValue from "./AppSelectValue.vue";
import AppSelectRoot from "./AppSelectRoot.vue";
import AppSelectPlaceholder from "./AppSelectPlaceholder.vue";

export const AppSelect = {
    Root: AppSelectRoot,
    Activator: AppSelectActivator,
    Content: AppSelectContent,
    Value: AppSelectValue,
    Cue: AppSelectCue,
    Item: AppSelectItem,
    Placeholder: AppSelectPlaceholder,
};