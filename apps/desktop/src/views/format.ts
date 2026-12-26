export function fileSize(bytes: number, language: string) {
  const [unit, scale] =
    bytes >= 1e9 ? ["gigabyte", 1e9] : bytes >= 1e6 ? ["megabyte", 1e6] : ["kilobyte", 1e3];
  return new Intl.NumberFormat(language, {
    style: "unit",
    unit,
    maximumFractionDigits: 1,
  }).format(bytes / scale);
}

export const totalSize = (files: { size: number }[], language: string) =>
  fileSize(
    files.reduce((sum, { size }) => sum + size, 0),
    language,
  );

export function list(names: string[], language: string) {
  return new Intl.ListFormat(language).format(names);
}

export function shortNumber(count: number, language: string) {
  return new Intl.NumberFormat(language, { notation: "compact" }).format(count);
}

/** "today, 21:35", "yesterday, 21:35" or the date. */
export function dayAndTime(seconds: number, language: string) {
  const date = new Date(seconds * 1000);
  const midnight = (day: Date) => new Date(day.getFullYear(), day.getMonth(), day.getDate());
  const days = Math.round((midnight(date).getTime() - midnight(new Date()).getTime()) / 86_400_000);
  if (days !== 0 && days !== -1) {
    return date.toLocaleString(language, { dateStyle: "medium", timeStyle: "short" });
  }
  const day = new Intl.RelativeTimeFormat(language, { numeric: "auto" }).format(days, "day");
  return `${day}, ${date.toLocaleTimeString(language, { timeStyle: "short" })}`;
}

export function duration(seconds: number, language: string) {
  const [unit, value] =
    seconds < 60
      ? ["second", seconds]
      : seconds < 3600
        ? ["minute", seconds / 60]
        : ["hour", seconds / 3600];
  return new Intl.NumberFormat(language, {
    style: "unit",
    unit,
    maximumFractionDigits: 0,
  }).format(Math.ceil(value));
}
