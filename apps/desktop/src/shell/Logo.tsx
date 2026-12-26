import mark from "../../../../assets/brand/mark.svg";

export function Logo() {
  return (
    <p className="brand" data-tauri-drag-region>
      <img src={mark} alt="" draggable={false} />
      <svg viewBox="0 6 340 60" role="img" aria-label="GummiHub">
        <path d="M46 22A20.5 20.5 0 1 0 49 40H33M64 30V47a11 11 0 0 0 22 0V30M86 47V58M101 58V30M101 40a9.5 9.5 0 0 1 19 0V58M120 40a9.5 9.5 0 0 1 19 0V58M154 58V30M154 40a9.5 9.5 0 0 1 19 0V58M173 40a9.5 9.5 0 0 1 19 0V58M207 30V58M207 14.5V14.6" />
        <path
          className="hub"
          d="M224 14V58M253 14V58M224 36H253M268 30V47a11 11 0 0 0 22 0V30M290 47V58M305 14V58M305 44a13.5 14 0 1 1 27 0a13.5 14 0 1 1 -27 0"
        />
      </svg>
    </p>
  );
}
