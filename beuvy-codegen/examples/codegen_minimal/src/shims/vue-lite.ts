export function computed<T>(getter: () => T): { readonly value: T } {
  return { get value() { return getter(); } };
}

export function defineProps<T>(): T {
  return undefined as unknown as T;
}
