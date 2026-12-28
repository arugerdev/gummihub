import { useEffect, useState } from "react";
import { communityImage } from "../community";
import { choosePicture, loadArtwork, loadBackdrop, type Artwork } from "../ipc";

const QUALITY = 0.82;
/** As text. The server takes up to 700 KiB. */
const MAX_SHARED_LENGTH = 900_000;

export function toDataUrl(bytes: ArrayBuffer) {
  return new Promise<string>((resolve, reject) => {
    const type = { 0x89: "image/png", 0x52: "image/webp" }[new Uint8Array(bytes)[0] ?? 0];
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === "string") resolve(reader.result);
    };
    reader.onerror = () => {
      reject(new Error("The picture cannot be read"));
    };
    reader.readAsDataURL(new Blob([bytes], { type: type ?? "image/jpeg" }));
  });
}

/** Kept for as long as GummiHub is open: they change very rarely. */
const artwork = new Map<string, Promise<string | null>>();
let picture: Promise<string | null> | null = null;

function useLoaded(load: (() => Promise<string | null>) | null, key: string) {
  const [loaded, setLoaded] = useState<{ key: string; url: string | null } | null>(null);
  useEffect(() => {
    let current = true;
    load?.().then(
      (url) => {
        if (current) setLoaded({ key, url });
      },
      () => {
        if (current) setLoaded({ key, url: null });
      },
    );
    return () => {
      current = false;
    };
    // `key` says when it is another one.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);
  return loaded?.key === key ? loaded.url : undefined;
}

/** `undefined` until it is known, `null` if this computer does not have it. */
export function useArtwork(kind: Artwork, name: string | null) {
  const key = `${kind}-${name ?? ""}`;
  return useLoaded(
    name === null
      ? null
      : async () => {
          const known =
            artwork.get(key) ??
            loadArtwork(kind, name).then((bytes) =>
              bytes.byteLength > 0 ? toDataUrl(bytes) : null,
            );
          artwork.set(key, known);
          const url = await known;
          // The game may be installed later.
          if (url === null) artwork.delete(key);
          return url;
        },
    key,
  );
}

/** The picture that the user chose for the start page. */
export function useOwnBackdrop(wanted: boolean) {
  return useLoaded(wanted ? () => (picture ??= loadBackdrop()) : null, String(wanted));
}

const shared = new Map<number, Promise<string>>();
const MAX_SHARED = 200;

/** A picture that someone published. */
export function useSharedPicture(id: number | null) {
  return useLoaded(
    id === null
      ? null
      : () => {
          const known = shared.get(id) ?? communityImage(id).then(toDataUrl);
          shared.set(id, known);
          // It can be tried again, and only the last ones are kept.
          known.catch(() => shared.delete(id));
          const [oldest] = shared.keys();
          if (shared.size > MAX_SHARED && oldest !== undefined) shared.delete(oldest);
          return known;
        },
    String(id),
  );
}

/** One to publish, whole and only with what is seen in it. */
export async function choosePictureToShare(title: string) {
  const bitmap = await chooseBitmap(title);
  if (bitmap === null) return null;
  for (const [side, quality] of [
    [1600, QUALITY],
    [1280, 0.7],
    [960, 0.6],
  ] as const) {
    const scale = Math.min(1, side / Math.max(bitmap.width, bitmap.height));
    const url = draw(bitmap, bitmap.width * scale, bitmap.height * scale, quality);
    if (url.length < MAX_SHARED_LENGTH) return url;
  }
  // eslint-disable-next-line @typescript-eslint/only-throw-error
  throw { reason: "pictureTooBig", subject: null, detail: "It does not fit" };
}

export function forgetOwnBackdrop() {
  picture = null;
}

async function chooseBitmap(title: string) {
  const bytes = await choosePicture(title);
  if (bytes.byteLength === 0) return null;
  return createImageBitmap(new Blob([bytes])).catch((error: unknown) => {
    // eslint-disable-next-line @typescript-eslint/only-throw-error
    throw { reason: "pictureUnreadable", subject: null, detail: String(error) };
  });
}

/** In the middle, and covering everything. */
function draw(bitmap: ImageBitmap, width: number, height: number, quality: number) {
  const scale = Math.max(width / bitmap.width, height / bitmap.height);
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(width);
  canvas.height = Math.round(height);
  const [w, h] = [bitmap.width * scale, bitmap.height * scale];
  canvas.getContext("2d")?.drawImage(bitmap, (width - w) / 2, (height - h) / 2, w, h);
  return canvas.toDataURL("image/webp", quality);
}

/** Lets the user choose a picture and makes it fit. `null` if they choose none. */
export async function choosePictureOf(title: string, width: number, height: number) {
  const bitmap = await chooseBitmap(title);
  if (bitmap === null) return null;
  const url = draw(bitmap, width, height, QUALITY);
  bitmap.close();
  return url;
}
