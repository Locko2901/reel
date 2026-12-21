// Which pictures a run takes: all with no names, else each named by its path under docs/
// (img/app-settings.png) or by its file name alone (app-settings.png, every picture of that name).
export const picker = (names) => (path) => !names.length || names.some((n) => n === path || n === `docs/${path}` || n === path.split('/').pop());
