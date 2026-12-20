import AxeBuilder from '@axe-core/playwright';
import { expect, type Page } from '@playwright/test';

/**
 * Waits until the page has stopped moving: its fonts are in, and nothing is fading in or out.
 * Halfway through its fade-in a dialog is see-through, and its text too pale.
 */
export async function settle(page: Page): Promise<void> {
  await page.evaluate(() => document.fonts.ready);
  await expect(page.locator('[data-entering], [data-exiting]')).toHaveCount(0);
}

export async function expectAccessible(page: Page, skipRules: string[] = []): Promise<void> {
  await settle(page);
  const result = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
    .disableRules(skipRules)
    .analyze();
  expect(result.violations).toEqual([]);
}

/** No sideways scrolling, nothing past the edges and no text cut off. */
export async function expectFits(page: Page): Promise<void> {
  const problems = await page.evaluate(() => {
    const width = document.documentElement.clientWidth;
    const found: string[] = [];
    const extra = document.documentElement.scrollWidth - width;
    if (extra > 0) found.push(`the page scrolls sideways by ${String(extra)}px`);
    for (const element of document.querySelectorAll('#root *')) {
      if (element.closest('.skip-link, .visually-hidden, svg')) continue;
      // A register's scroll area is the one place allowed to scroll sideways
      // (DESIGN_SYSTEM). The area itself is still checked.
      if (element.parentElement?.closest('.register-scroll')) continue;
      const box = element.getBoundingClientRect();
      const name = `${element.tagName.toLowerCase()}.${element.className}`;
      if (box.width > 0 && (box.left < -0.5 || box.right > width + 0.5)) {
        found.push(`${name} passes the edge`);
      }
      // A field scrolls what was typed into it. Its own edges are checked above.
      const scrolls =
        ['SELECT', 'INPUT'].includes(element.tagName) ||
        element.classList.contains('register-scroll');
      if (!scrolls && element.scrollWidth > element.clientWidth + 1) {
        if (getComputedStyle(element).display !== 'inline') found.push(`${name} overflows`);
      }
    }
    return found;
  });
  expect(problems).toEqual([]);
}

/** Every control is at least 44px high, the size in the design tokens. */
export async function expectTouchTargets(page: Page): Promise<void> {
  // Read in one go, so that a page that is still settling cannot lose a control halfway.
  const small = await page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>('button, select, header a')].flatMap((control) => {
      const { width, height } = control.getBoundingClientRect();
      // For screen readers only, such as the second close button of a dialog.
      const parent = control.parentElement?.getBoundingClientRect();
      if (width === 0 || (parent && parent.width <= 1 && parent.height <= 1)) return [];
      // Firefox places boxes at fractions of a pixel: 43.9999px is a 44px box.
      return height >= 44 - 0.01 ? [] : [`${control.innerText}: ${String(height)}px`];
    }),
  );
  expect(small).toEqual([]);
}
