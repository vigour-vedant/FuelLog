const pad = (value: number) => String(value).padStart(2, "0");
export const localIsoDate = (date = new Date()) => `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
export const shiftIsoDate = (value: string, days: number) => { const [year, month, day] = value.split("-").map(Number); return localIsoDate(new Date(year, month - 1, day + days)); };
export const formatDate = (value: string) => new Intl.DateTimeFormat(undefined, { weekday: "long", month: "long", day: "numeric", year: "numeric" }).format(new Date(`${value}T12:00:00`));
