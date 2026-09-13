declare module "*.vue" {
  const component: unknown;
  export default component;
}

declare function defineProps<T>(): T;
declare function $t(key: string): string;

interface BeuvyClientRect {
  left: number;
  top: number;
  right: number;
  bottom: number;
  x: number;
  y: number;
  width: number;
  height: number;
}

interface String {
  getBoundingClientRect(): BeuvyClientRect;
}
