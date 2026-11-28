export const Unsafe = {
    inverseCovariance<T, R extends T>(value: T): R {
        // @ts-ignore
        return value;
    }
};