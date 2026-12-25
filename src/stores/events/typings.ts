import { Prettify } from "../../types";
import { RGBColor, Service } from "../config";

export namespace AppEvents {
    export interface StreamInfoUpdatePayload { 
        service: string;
        title: string;
        loggedInAs?: string;
        liveSince?: string;
        viewerCount?: number;
        followers?: number;
        onAir: boolean;
    }
    export interface StreamInfoInvalidatePayload {
        service: string;
    }
}

export namespace ServiceEvents { 
    export interface RequiresSignInPayload {
        platform: keyof MofuServiceList;
        code?: string;
        url: string;
        expiresIn: number;
    }
}

export interface MofuAppEventTypeLookup {
    commentCleared: null;
    commentDeleted: { id: string };
    streamInfoUpdate: AppEvents.StreamInfoUpdatePayload;
    streamInfoInvalidate: AppEvents.StreamInfoInvalidatePayload;
    closeRequested: null;
}

export interface MofuEventTypeLookup {
    serviceConnected: { id: string };
    serviceDisconnected: { id: string };
    serviceDeactivated: { id: string };
    commentCreated: MofuComment;
    commentExported: MofuComment;
    requiresSignIn: ServiceEvents.RequiresSignInPayload;
    platformDisconnected: { platform: MofuServiceVariant };
}

export interface MofuServiceList { 
    twitch: MofuTwitchCommentData
}

export type MofuServiceVariant = keyof MofuServiceList;

export interface MofuBadge { 
    url: string;
    label: string;
}

export interface MofuCommentData {
    id: string;
    profileImage: string;
    name: string;
    comment: string;
    displayName: string;
    nickname: string;
    hasGift: boolean;
    userId: string;
    badges: MofuBadge[];
    notificationRenderers: MofuNotificationRenderer[],
    renderers: MofuCommentRenderer[];
    timestamp: string;
    replyCommentId?: string;
}

export namespace Twitch {
    interface RewardImage {
        url_1x: string;
        url_2x: string;
        url_4x: string;
    }
    interface MaxPerStream {
        is_enabled: boolean;
        max_per_stream: number;
    }
    interface MaxPerUserPerStream {
        is_enabled: boolean;
        max_per_user_per_stream: number;
    }
    interface GlobalCooldown {
        is_enabled: boolean;
        global_cooldown_seconds: number;
    }
    export interface Reward {
        id: string;
        channel_id: string;
        title: string;
        prompt: string;
        cost: number;
        is_user_input_required: boolean;
        is_sub_only: boolean;
        image: RewardImage | null;
        default_image: RewardImage;
        background_color: string;
        is_enabled: boolean;
        is_paused: boolean;
        is_in_stock: boolean;
        max_per_stream: MaxPerStream;
        should_redemptions_skip_request_queue: boolean;
        template_id: any;
        updated_for_indicator_at: string;
        max_per_user_per_stream: MaxPerUserPerStream;
        global_cooldown: GlobalCooldown;
        redemptions_redeemed_current_stream: any;
        cooldown_expires_at: string;
        reward_type?: string;
        bits_cost?: number;
        default_bits_cost?: number;
        pricing_type?: string;
    }
    export interface CustomPowerUp {
        id: string;
        channel_id: string;
        title: string;
        prompt: string;
        bits: number;
        is_user_input_required: boolean;
        is_sub_only: boolean;
        image: RewardImage | null;
        default_image: RewardImage;
        background_color: string;
        is_enabled: boolean;
        is_paused: boolean;
        is_in_stock: boolean;
        max_per_stream: MaxPerStream;
        template_id: any;
        updated_for_indicator_at: string;
        max_per_user_per_stream: MaxPerUserPerStream;
        global_cooldown: GlobalCooldown;
        redemptions_redeemed_current_stream: any;
        cooldown_expires_at: string;
        reward_type?: string;
        bits_cost?: number;
        default_bits_cost?: number;
        pricing_type?: string;
    }
    interface User {
        id: string;
        login: string;
        display_name: string;
    }
    export interface Redemption {
        id: string;
        user: User;
        channel_id: string;
        redeemed_at: string;
        reward: Reward;
        user_input?: string;
        status: string;
        cursor: string;
    }
    export interface PowerUpRedemption {
        id: string;
        user: User;
        channel_id: string;
        redeemed_at: string;
        custom_power_up: CustomPowerUp;
        user_input?: string;
        status: string;
        cursor: string;
    }
}

type RewardType = "channelPoint" | "powerUp";

export type MofuTwitchMessageEffects = "gigantified" | "simmer" | "rainbow-eclipse" | "cosmic-abyss";

interface MofuTwitchSourceRoom {
    id: string;
    login: string;
    name: string;
    profileImage: string;
    isOwn: boolean;
}

export interface MofuTwitchCommentData<R extends RewardType = RewardType> extends MofuCommentData {
    bits?: number;
    reward?: R extends "channelPoint" ? Twitch.Reward : Twitch.CustomPowerUp;
    redemption?: R extends "channelPoint" ? Twitch.Redemption : Twitch.PowerUpRedemption;
    /** @deprecated */
    origin: string;
    effect?: MofuTwitchMessageEffects;
    sourceRoom?: MofuTwitchSourceRoom;
}

export interface MofuComment<
    K extends keyof MofuServiceList = keyof MofuServiceList,
    KK extends keyof MofuServiceList = K extends infer A ? A extends keyof MofuServiceList ? A : never : never
> { 
    service: KK;
    data: MofuServiceList[KK];
    color: RGBColor,
    url: string;
    id: string;
}

export interface MofuCommentTextRenderer {
    type: "text";
    content: string;
}

export interface MofuCommentUrlRenderer {
    type: "url";
    content: string;
}

export interface MofuCommentEmoteRenderer { 
    type: "emote";
    name: string;
    url: string;
    gigantified?: boolean;
}

export interface MofuCommentTwitchCheermoteRenderer { 
    type: "twitchCheermote";
    name: string;
    url: string;
    bits: number;
}

export interface MofuCommentMentionRenderer { 
    type: "mention";
    content: string;
}

export type MofuCommentRenderer =
    | MofuCommentTextRenderer
    | MofuCommentUrlRenderer
    | MofuCommentEmoteRenderer
    | MofuCommentTwitchCheermoteRenderer
    | MofuCommentMentionRenderer;

/** @deprecated */
export interface MofuRaidRendererV1 {
    type: "raid";
    amount: number;
    from_shared: boolean;
}

export interface MofuRaidRendererV2 {
    type: "raid";
    amount: number;
    fromShared: boolean;
}

export type MofuRaidRenderer =
    | MofuRaidRendererV1
    | MofuRaidRendererV2;

export interface MofuWatchStreakRenderer { 
    type: "watchStreak";
    amount: number;
}

export interface MofuPaidSubscriptionRenderer {
    type: "paidSubscription",
    tier: number | string;
    cumulative?: number;
    streak?: number;
}

export interface MofuCommunitySubGiftRenderer {
    type: "communitySubGift",
    tier: number | string;
    amount: number;
}

/** @deprecated */
export interface MofuGiftSubscriptionRendererV1 {
    type: "giftSubscription",
    tier: number | string;
    recipient_name: string;
}

export interface MofuGiftSubscriptionRendererV2 {
    type: "giftSubscription",
    tier: number | string;
    recipientName: string;
}

export type MofuGiftSubscriptionRenderer =
    | MofuGiftSubscriptionRendererV1
    | MofuGiftSubscriptionRendererV2;

export interface MofuRedeemableRenderer { 
    type: "redeemable";
    image: { type: "monochrome" | "colored", url: string };
    title: string;
    unit: string;
    description?: string;
    amount: number;
}

export interface MofuOneCommeRenderer {
    type: "onecommeNotice";
}

export type MofuNotificationRenderer =
    | MofuRaidRenderer
    | MofuWatchStreakRenderer
    | MofuPaidSubscriptionRenderer
    | MofuCommunitySubGiftRenderer
    | MofuGiftSubscriptionRenderer
    | MofuRedeemableRenderer
    | MofuOneCommeRenderer;

type MofuEventData<K> = K extends infer A
    ? A extends keyof MofuEventTypeLookup
        ? MofuEventTypeLookup[A]
        : unknown
    : never;

export type MofuEvent<K extends string = keyof MofuEventTypeLookup> = K extends any
    ? { event: K, data: MofuEventData<K> }
    : { event: string, data: unknown };

type MofuAppEventData<K> = K extends infer A
    ? A extends keyof MofuAppEventTypeLookup
        ? MofuAppEventTypeLookup[A]
        : unknown
    : never;

export type MofuAppEvent<K extends string = keyof MofuAppEventTypeLookup> = Prettify<K extends any
    ? { event: K, data: MofuAppEventData<K> }
    : { event: string, data: unknown }>;