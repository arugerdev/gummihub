export function TechnicalDetail({ label, text }: { label: string; text: string }) {
  return (
    <details>
      <summary>{label}</summary>
      <p className="path">{text}</p>
    </details>
  );
}
