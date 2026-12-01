import type { Prettify, ConstructorOf, RequiredKeys } from "@/types";

export namespace Tuples {
    // Exists so we can use tuple-like type annotation instead of just arrays
    export function create<TArgs extends any[]>(...args: TArgs) {
        return args;
    }
}

export namespace Validation {
    export function exists<T>(x: T) {
        if (typeof x === "undefined" || x === null)
            throw new Error("The provided value cannot be null or undefined.");
    }
}

export type BooleanAnd<A extends boolean, B extends boolean> =
    A extends true
    ? (B extends true ? true : B extends false ? false : boolean)
    : (A extends false ? false : boolean);

export type BooleanOr<A extends boolean, B extends boolean> =
    A extends true ? true :
    B extends true ? true : boolean;

export type BooleanInvert<A extends boolean> =
    A extends true ? false :
    A extends false ? true : boolean;

export type FailWhen<A extends boolean, T> =
    A extends true ? never :
    A extends false ? T : never;

export type GuessNonNullable<T> = T extends NonNullable<T> ? true : boolean;

/**
 * Represents an optional value.
 * 
 * Every `Option<T>` is either `Some` and contains a value, or `None`, and does not.
 */
export class Option<T, TIsSome extends boolean = boolean> {
    static #isInternalConstructing = false;
    static #noneSingleton = (() => {
        Option.#isInternalConstructing = true;
        return new Option<never, false>();
    })();

    #hasValue: TIsSome;
    #value: T | null | undefined = undefined;

    private constructor();
    private constructor(value: T);
    private constructor(value: T | null | undefined, hasValuePrecalculated: boolean);
    private constructor(value?: T | null | undefined, hasValuePrecalculated?: boolean) {
        if (!Option.#isInternalConstructing) {
            throw new Error("Use Option.{some, none, infer} instead.");
        }
        Option.#isInternalConstructing = false;

        // @ts-ignore
        this.#hasValue = typeof hasValuePrecalculated === "boolean"
            ? hasValuePrecalculated
            : typeof value !== "undefined" && value !== null;
        this.#value = value!;
    }

    public static some<T>(value: T): Option<T, true> {
        Option.#isInternalConstructing = true;
        return new Option(value);
    }

    public static none<T = never>(): Option<T, false> {
        return Option.#noneSingleton;
    }

    public static infer(value?: null | undefined): Option<never, false>
    public static infer<T>(value: NonNullable<T>): Option<T, true>
    public static infer<T>(value: T | null | undefined): Option<T>
    public static infer<T>(value: T | null | undefined): Option<T> {
        let hasValue = typeof value !== "undefined" && value !== null;
        if (!hasValue) return Option.#noneSingleton;

        Option.#isInternalConstructing = true;
        return new Option(value, hasValue);
    }

    public static query<O extends {}>(object: O): {
        [P in keyof O]-?: Option<NonNullable<O[P]>, GuessNonNullable<O[P]>>
    };
    public static query<O extends {}, K extends keyof O>(object: O, key: K): Option<NonNullable<O[K]>, GuessNonNullable<O[K]>>;
    public static query<O extends {}, K extends keyof O>(object: O, keys: K[]): {
        [P in K]-?: Option<NonNullable<O[P]>, GuessNonNullable<O[P]>>
    };
    public static query<O extends {}, K extends keyof O>(object: O, keys?: K | K[]): Option<NonNullable<O[K]>, GuessNonNullable<O[K]>> | {
        [P in K]-?: Option<NonNullable<O[P]>, GuessNonNullable<O[P]>>
    } {
        const result = <ReturnType<typeof Option.query<O, K>>>{};

        if (typeof keys === "string" || typeof keys === "number" || typeof keys === "symbol") {
            if (!Object.hasOwn(object, keys)) {
                // @ts-ignore
                return Option.none();
            } else {
                // @ts-ignore
                return Option.infer(object[keys]);
            }
        }

        if (typeof keys === "undefined") {
            // @ts-ignore   
            return new Proxy(object, {
                get(target, prop) {
                    if (!Object.hasOwn(object, prop)) {
                        // @ts-ignore
                        return Option.none();
                    } else {
                        // @ts-ignore
                        return Option.infer(target[prop]);
                    }
                }
            });
        }

        if (!Array.isArray(keys)) {
            throw new Error("Keys must be an array or a single key.");
        }

        for (const key of keys) {
            if (!Object.hasOwn(object, key)) {
                // @ts-ignore
                result[key] = Option.none();
            } else {
                // @ts-ignore
                result[key] = Option.infer(object[key]);
            }
        }
        return result;
    }

    /**
     * Returns `true` if the option is a `Some` value.
     */
    public isSome(): this is Option<T, true> {
        return this.#hasValue;
    }

    /**
     * Returns `true` if the option is a `None` value.
     */
    public isNone(): this is Option<T, false> {
        return !this.#hasValue;
    }

    public unwrap(): FailWhen<BooleanInvert<TIsSome>, T> {
        if (!this.#hasValue) {
            throw new Error("Cannot unwrap a None value.");
        }

        // @ts-ignore
        return this.#value!;
    }

    public map<R extends {}>(transformer: (value: T) => R): Option<R, TIsSome> {
        return this.#hasValue
            // @ts-ignore
            ? Option.infer(transformer(this.#value!))
            // @ts-ignore
            : Option.#noneSingleton;
    }

    public flatMap<R, F extends boolean>(transformer: (value: T) => Option<R, F>): Option<R, BooleanAnd<F, TIsSome>> {
        return this.#hasValue
            // @ts-ignore
            ? transformer(this.#value!)
            // @ts-ignore
            : Option.#noneSingleton;
    }

    public flatten(): T extends Option<infer I> ? Option<I, TIsSome> : Option<T, TIsSome> {
        if (!this.#hasValue)
            // @ts-ignore
            return Option.#noneSingleton;

        // @ts-ignore
        return this.flatMap(x => x instanceof Option ? x : Option.some(x));
    }

    public ifSome(consumer: (value: T) => void): Option<T, TIsSome> {
        if (this.#hasValue) {
            consumer(this.#value!);
        }

        return this;
    }

    public or<F extends boolean>(value: Option<T, F>): Option<T, BooleanOr<TIsSome, F>> {
        // @ts-ignore
        return this.#hasValue ? this : value;
    }

    public orElse(value: T): T {
        return this.#hasValue ? this.#value! : value;
    }

    public orGet<F extends boolean>(value: () => Option<T, F>): Option<T, BooleanOr<TIsSome, F>> {
        // @ts-ignore
        return this.#hasValue ? this : value();
    }

    public orElseGet(value: () => T): T {
        return this.#hasValue ? this.#value! : value();
    }

    public ifNone(run: () => void): Option<T, TIsSome> {
        if (!this.#hasValue) {
            run();
        }

        return this;
    }

    /**
     * Returns `None` if the option is `None`, otherwise calls `predicate` with the wrapped value and returns:
     * - `Some(t)` if `predicate` returns `true` (where `t` is the wrapped value), and
     * - `None` if `predicate` returns `false`.
     * 
     * This function works similar to {@link Array.filter}. You can imagine the `Option<T>` being an iterator
     * over one or zero elements. `filter()` lets you decide which elements to keep.
     */
    public filter<F extends boolean>(predicate: (value: T) => F): Option<T, BooleanAnd<F, TIsSome>> {
        if (this.#hasValue && predicate(this.#value!)) {
            // @ts-ignore
            return this;
        }

        // @ts-ignore
        return Option.#noneSingleton;
    }

    /**
     * Zip this option and another option with function `func`.
     * 
     * If this option is `Some(s)` and `other` is `Some(o)`, this method returns `Some(func(s, o))`.
     * Otherwise, `None` is returned.
     * 
     * If the function `func` is not provided, this method zips two options into a tuple. (`[s, o]`) 
     */
    public zip<O, OF extends boolean, R = [T, O]>(other: Option<O, OF>, func?: (first: T, second: O) => R): Option<R, BooleanAnd<TIsSome, OF>> {
        // @ts-ignore
        if (!this.#hasValue) return Option.#noneSingleton;
        // @ts-ignore
        if (!other.#hasValue) return Option.#noneSingleton;

        func = func ?? ((a, b) => [a, b] as R);
        // @ts-ignore
        return Option.some(func(this.#value!, other.#value!));
    }

    /**
     * Zip this option and another option with function `func`.
     * 
     * If this option is `Some(s)` and `other` is `Some(o)`, this method returns `Some(func(s, o))`.
     * Otherwise, `None` is returned.
     * 
     * If the function `func` is not provided, this method zips two options into a tuple. (`[s, o]`) 
     */
    public zipFrom<O, OF extends boolean, R = [T, O]>(otherFunc: (o: T) => Option<O, OF>, func?: (first: T, second: O) => R): Option<R, BooleanAnd<TIsSome, OF>> {
        // @ts-ignore
        if (!this.#hasValue) return Option.#noneSingleton;

        const other = otherFunc(this.#value!);

        // @ts-ignore
        if (!other.#hasValue) return Option.#noneSingleton;

        func = func ?? ((a, b) => [a, b] as R);
        // @ts-ignore
        return Option.some(func(this.#value!, other.#value!));
    }

    /**
     * Cast the underlying value to another type.
     * 
     * If this option is `Some` and the cast succeeds, this method returns the value wrapped with `Some`.
     * Otherwise, `None` is returned.
     */
    public cast<C>(constructor: ConstructorOf<C>): Option<C, BooleanAnd<TIsSome, T extends C ? true : boolean>> {
        // @ts-ignore
        if (!this.#hasValue) return Option.#noneSingleton;

        const value = this.#value;
        if (value instanceof constructor) {
            // @ts-ignore
            return Option.some(value);
        }

        // @ts-ignore
        return Option.#noneSingleton;
    }

    public get [Symbol.toStringTag](): string {
        return this.#hasValue ? `Some(${this.#value})` : "None";
    }
}

interface ResultValueType<T, E> {
    success: T,
    error: E
}

type ResultVariantsAndLookup = ResultValueType<
    ResultValueType<"success", "error">,
    ResultValueType<"error", "error">
>;

type ResultVariants = Prettify<keyof ResultValueType<never, never>>;

type ResultVariantsAnd<A extends ResultVariants, B extends ResultVariants> =
    ResultVariantsAndLookup[A][B];

type ResultIsSuccess<V extends ResultVariants> = ResultValueType<true, false>[V];
type ResultIsError<V extends ResultVariants> = ResultValueType<false, true>[V];

/**
 * Represents either success or failure.
 */
export abstract class Result<T, E, TVariant extends ResultVariants = ResultVariants> {
    public static success<T, E = never>(value: T): Result<T, E, "success"> {
        return new ResultSuccess(value);
    }

    public static error<E, T = never>(error: E): Result<T, E, "error"> {
        return new ResultError(error);
    }

    public static run<T>(fn: () => T): Result<T, unknown> { 
        try {
            const result = fn();
            return Result.success(result);
        } catch (ex) {
            return Result.error(ex);
        }
    }

    public static process<T, E>(iterable: IteratorObject<Result<T, E>>): Result<T[], E> {
        const arr = <T[]>[];

        for (const child of iterable) {
            if (child.isError()) {
                child.unwrapErr();
                return Result.error(child.unwrapErr());
            }

            if (child.isSuccess()) {
                arr.push(child.unwrap());
            }
        }

        return Result.success(arr);
    }

    public abstract isSuccess(): this is Result<T, E, "success">;
    public abstract isError(): this is Result<T, E, "error">;

    public abstract unwrap(): ResultValueType<T, never>[TVariant];
    public abstract unwrapErr(): ResultValueType<never, E>[TVariant];

    public abstract expect<U>(msg: U): ResultValueType<T, never>[TVariant];
    public abstract expectErr<U>(msg: U): ResultValueType<never, E>[TVariant];

    public abstract map<R>(transformer: (value: T) => R): Result<R, E, TVariant>;
    public abstract mapError<R>(transformer: (err: E) => R): Result<T, R, TVariant>;

    public abstract flatMap<R, V extends ResultVariants>(
        transformer: (value: T) => Result<R, E, V>): Result<R, E, ResultVariantsAnd<TVariant, V>>;
    public abstract flatMapError<R, V extends ResultVariants>(
        transformer: (err: E) => Result<T, R, V>): Result<T, R, ResultVariantsAnd<TVariant, V>>;
    
    public orElseTry(transformer: (err: E) => T): Result<T, unknown> {
        return this.flatMapError(err => Result.run(() => transformer(err)));
    }
    
    /**
     * Converts from `Result<T, E>` to `Option<T>`.
     * 
     * Converts this result into an `Option<T>`, and discarding the error, if any.
     */
    public abstract toSuccess(): Option<T, ResultIsSuccess<TVariant>>;

    /**
     * Converts from `Result<T, E>` to `Option<E>`.
     * 
     * Converts this result into an `Option<E>`, and discarding the success value, if any.
     */
    public abstract toError(): Option<E, ResultIsError<TVariant>>;

    /**
     * Calls a function with a reference to the contained value if `Success`.
     * Returns the original `Result`.
     */
    public abstract ifSuccess(consumer: (value: T) => void): Result<T, E, TVariant>;

    /**
     * Calls a function with a reference to the contained value if `Error`.
     * Returns the original `Result`. 
     */
    public abstract ifError(consumer: (err: E) => void): Result<T, E, TVariant>;
}

class ResultSuccess<T, E = never> extends Result<T, E, "success"> {
    #value: T;

    constructor(value: T) {
        super();
        this.#value = value;
    }

    public isSuccess(): this is Result<T, E, "success"> {
        return true;
    }

    public isError(): this is Result<T, E, "error"> {
        return false;
    }

    public unwrap(): T {
        return this.#value;
    }

    public unwrapErr(): never {
        throw new Error("Cannot unwrap error from a successful Result")
    }

    public expect<U>(msg: U): T {
        return this.#value;
    }

    public expectErr<U>(msg: U): never {
        throw msg;
    }

    public map<R>(transformer: (value: T) => R): Result<R, E, "success"> {
        // @ts-ignore
        return new ResultSuccess(transformer(this.#value));
    }

    public mapError<R>(transformer: (err: E) => R): Result<T, R, "success"> {
        // @ts-ignore
        return this;
    }

    public flatMap<R, V extends ResultVariants>(transformer: (value: T) => Result<R, E, V>): Result<R, E, ResultVariantsAnd<"success", V>> {
        // @ts-ignore
        return transformer(this.#value);
    }

    public flatMapError<R, V extends ResultVariants>(transformer: (err: E) => Result<T, R, V>): Result<T, R, ResultVariantsAnd<"success", V>> {
        // @ts-ignore
        return this;
    }

    public toSuccess(): Option<T, true> {
        return Option.some(this.#value);
    }

    public toError(): Option<E, false> {
        return Option.none();
    }

    public ifSuccess(consumer: (value: T) => void): Result<T, E, "success"> {
        consumer(this.#value);
        return this;
    }

    public ifError(consumer: (err: E) => void): Result<T, E, "success"> {
        return this;
    }
}

class ResultError<E, T = never> extends Result<T, E, "error"> {
    #error: E;

    constructor(error: E) {
        super();
        this.#error = error;
    }

    public isSuccess(): this is Result<T, E, "success"> {
        return false;
    }

    public isError(): this is Result<T, E, "error"> {
        return true;
    }

    public unwrap(): never {
        throw new Error("Cannot unwrap value from an Error");
    }

    public unwrapErr(): E {
        return this.#error;
    }

    public expect<U>(msg: U): never {
        throw msg;
    }

    public expectErr<U>(msg: U): E {
        return this.#error;
    }

    public map<R>(transformer: (value: T) => R): Result<R, E, "error"> {
        // @ts-ignore
        return this;
    }

    public mapError<R>(transformer: (err: E) => R): Result<T, R, "error"> {
        return new ResultError(transformer(this.#error));
    }

    public flatMap<R, V extends ResultVariants>(transformer: (value: T) => Result<R, E, V>): Result<R, E, ResultVariantsAnd<"error", V>> {
        // @ts-ignore
        return this;
    }

    public flatMapError<R, V extends ResultVariants>(transformer: (err: E) => Result<T, R, V>): Result<T, R, ResultVariantsAnd<"error", V>> {
        // @ts-ignore
        return transformer(this.#error);
    }

    public toSuccess(): Option<T, false> {
        return Option.none();
    }

    public toError(): Option<E, true> {
        return Option.some(this.#error);
    }

    public ifSuccess(consumer: (value: T) => void): Result<T, E, "error"> {
        // @ts-ignore
        return this;
    }

    public ifError(consumer: (err: E) => void): Result<T, E, "error"> {
        consumer(this.#error);
        // @ts-ignore
        return this;
    }
}

export abstract class ControlFlow<B, C = void> {
    public static continue<B>(): ControlFlow<B>;
    public static continue<B, C>(value: C): ControlFlow<B, C>;
    public static continue<B, C = void>(value?: C): ControlFlow<B, C> {
        return new ControlFlowContinue(value);
    }

    public static break<B, C = void>(value: B): ControlFlow<B, C> {
        return new ControlFlowBreak(value);
    }

    public abstract get isBreak(): boolean;
    public abstract get isContinue(): boolean;

    public abstract toBreakValue(): Option<B>;
    public abstract toBreakOk(): Result<B, C>;
    public abstract mapBreak<T>(transformer: (value: B) => T): ControlFlow<T, C>;

    public abstract toContinueValue(): Option<C>;
    public abstract toContinueOk(): Result<C, B>;
    public abstract mapContinue<T>(transformer: (value: C) => T): ControlFlow<B, T>;
}

class ControlFlowContinue<B, C = void> extends ControlFlow<B, C> {
    #value: C;

    constructor(value?: C) {
        super();
        // @ts-ignore
        this.#value = value;
    }

    public get isBreak(): false {
        return false;
    }

    public get isContinue(): true {
        return true;
    }

    public toBreakValue(): Option<B> {
        return Option.none();
    }

    public toBreakOk(): Result<B, C> {
        return Result.error(this.#value);
    }

    public mapBreak<T>(transformer: (value: B) => T): ControlFlow<T, C> {
        return ControlFlow.continue(this.#value);
    }

    public toContinueValue(): Option<C> {
        return Option.some(this.#value);
    }

    public toContinueOk(): Result<C, B> {
        return Result.success(this.#value);
    }

    public mapContinue<T>(transformer: (value: C) => T): ControlFlow<B, T> {
        return ControlFlow.continue(transformer(this.#value));
    }
}

class ControlFlowBreak<B, C = void> extends ControlFlow<B, C> {
    #value: B;

    constructor(value: B) {
        super();
        this.#value = value;
    }

    public get isBreak(): true {
        return true;
    }

    public get isContinue(): false {
        return false;
    }

    public toBreakValue(): Option<B> {
        return Option.some(this.#value);
    }

    public toBreakOk(): Result<B, C> {
        return Result.success(this.#value);
    }

    public mapBreak<T>(transformer: (value: B) => T): ControlFlow<T, C> {
        return ControlFlow.break(transformer(this.#value));
    }

    public toContinueValue(): Option<C> {
        return Option.none();
    }

    public toContinueOk(): Result<C, B> {
        return Result.error(this.#value);
    }

    public mapContinue<T>(transformer: (value: C) => T): ControlFlow<B, T> {
        return ControlFlow.break(this.#value);
    }
}

interface EitherValueType<L, R> {
    left: L,
    right: R
}

type EitherVariants = Prettify<keyof EitherValueType<never, never>>;
type EitherIsLeft<V extends EitherVariants> = EitherValueType<true, false>[V];
type EitherIsRight<V extends EitherVariants> = EitherValueType<false, true>[V];
type EitherSwapVariant<V extends EitherVariants> = EitherValueType<"right", "left">[V];

export abstract class Either<L, R, TVariant extends EitherVariants = EitherVariants> {
    public static left<L, R = never>(value: L): Either<L, R, "left"> {
        return new EitherLeft(value!);
    }

    public static right<R, L = never>(value: R): Either<L, R, "right"> {
        return new EitherRight(value!);
    }

    public abstract isLeft(): this is Either<L, R, "left">;
    public abstract isRight(): this is Either<L, R, "right">;
    public abstract toLeft(): Option<L, EitherIsLeft<TVariant>>
    public abstract toRight(): Option<R, EitherIsRight<TVariant>>
    public abstract unwrapLeft(): EitherValueType<L, never>[TVariant];
    public abstract unwrapRight(): EitherValueType<never, R>[TVariant];
    public abstract mapLeft<U>(transform: (value: NonNullable<L>) => NonNullable<U>): Either<U, R, TVariant>;
    public abstract mapRight<U>(transform: (value: NonNullable<R>) => NonNullable<U>): Either<L, U, TVariant>;
    public abstract swap(): Either<R, L, EitherSwapVariant<TVariant>>;
}

class EitherLeft<L, R> extends Either<L, R, "left"> {
    #value: NonNullable<L>

    constructor(value: NonNullable<L>) {
        super();
        Validation.exists(value);
        this.#value = value;
    }

    public isLeft(): this is Either<L, R, "left"> {
        return true;
    }

    public isRight(): this is Either<L, R, "right"> {
        return false;
    }

    public toLeft(): Option<L, true> {
        return Option.some(this.#value);
    }

    public toRight(): Option<R, false> {
        return Option.none();
    }

    public unwrapLeft(): L {
        return this.#value;
    }

    public unwrapRight(): never {
        throw new Error("Cannot unwrap Right value from Left.");
    }

    public mapLeft<U>(transform: (value: NonNullable<L>) => NonNullable<U>): Either<U, R, "left"> {
        return new EitherLeft(transform(this.#value));
    }

    public mapRight<U>(transform: (value: NonNullable<R>) => NonNullable<U>): Either<L, U, "left"> {
        // @ts-ignore
        return this;
    }

    public swap(): Either<R, L, "right"> {
        return new EitherRight(this.#value!);
    }
}

class EitherRight<L, R> extends Either<L, R, "right"> {
    #value: R

    constructor(value: NonNullable<R>) {
        super();
        Validation.exists(value);
        this.#value = value;
    }

    public isLeft(): this is Either<L, R, "left"> {
        return false;
    }

    public isRight(): this is Either<L, R, "right"> {
        return true;
    }

    public toLeft(): Option<L, false> {
        return Option.none();
    }

    public toRight(): Option<R, true> {
        return Option.some(this.#value);
    }

    public unwrapLeft(): never {
        throw new Error("Cannot unwrap Left value from Right.");
    }

    public unwrapRight(): R {
        return this.#value;
    }

    public mapLeft<U>(transform: (value: NonNullable<L>) => NonNullable<U>): Either<U, R, "right"> {
        // @ts-ignore
        return this;
    }

    public mapRight<U>(transform: (value: NonNullable<R>) => NonNullable<U>): Either<L, U, "right"> {
        return new EitherRight(transform(this.#value!));
    }

    public swap(): Either<R, L, "left"> {
        return new EitherLeft(this.#value!);
    }
}