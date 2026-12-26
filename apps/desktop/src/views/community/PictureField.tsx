import { ImagePlus, X } from "lucide-react";
import { useEffect, useState } from "react";
import { communityImage } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { choosePictureToShare, toDataUrl } from "../../ui/picture";

const MAX_IMAGES = 4;

export interface Pictures {
  images: string[];
  setImages: (images: string[]) => void;
  loading: boolean;
  toSend: () => string[];
}

/** Another version starts with the pictures of the last one. */
export function usePictures(before: number[]): Pictures {
  const [images, setImages] = useState<string[]>([]);
  const [loading, setLoading] = useState(before.length > 0);
  useEffect(() => {
    if (before.length === 0) return;
    let current = true;
    const loaded = before.map((id) => communityImage(id).then(toDataUrl));
    void Promise.allSettled(loaded).then((results) => {
      if (!current) return;
      setImages(results.flatMap((one) => (one.status === "fulfilled" ? [one.value] : [])));
      setLoading(false);
    });
    return () => {
      current = false;
    };
    // Only when it opens.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  return {
    images,
    setImages,
    loading,
    toSend: () => images.map((url) => url.slice(url.indexOf(",") + 1)),
  };
}

interface Props {
  label: string;
  title: string;
  pictures: Pictures;
}

export function PictureField({ label, title, pictures }: Props) {
  const { t } = useText();
  const { network } = useHub();
  const { images, setImages, loading } = pictures;
  return (
    <fieldset>
      <legend>{label}</legend>
      <ul className="cards small">
        {images.map((url, index) => (
          <li key={url} className="card">
            <img className="cover" src={url} alt={t.net.pictureOf(index + 1, title)} />
            <button
              type="button"
              className="icon-button"
              aria-label={t.net.removePicture(index + 1)}
              onClick={() => {
                setImages(images.filter((other) => other !== url));
              }}
            >
              <X aria-hidden="true" />
            </button>
          </li>
        ))}
      </ul>
      {loading && <p role="status">{t.connecting}</p>}
      {!loading && images.length < MAX_IMAGES && (
        <button
          type="button"
          aria-disabled={network.asking}
          onClick={() =>
            void network.ask(async () => {
              const url = await choosePictureToShare(t.choosePictureTitle);
              if (url !== null && !images.includes(url)) setImages([...images, url]);
            })
          }
        >
          <ImagePlus aria-hidden="true" />
          {t.net.addPicture}
        </button>
      )}
      <p className="aside">{t.net.picturesNote}</p>
    </fieldset>
  );
}
