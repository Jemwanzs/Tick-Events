import AxeBuilder from '@axe-core/playwright';
import { expect, type Page } from '@playwright/test';

export async function expectAccessible(page: Page, skipRules: string[] = []): Promise<void> {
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
  for (const control of await page.locator('button, select, header a').all()) {
    const box = await control.boundingBox();
    // Firefox places boxes at fractions of a pixel: 43.9999px is a 44px box.
    if (box) expect(box.height, await control.innerText()).toBeGreaterThanOrEqual(44 - 0.01);
  }
}
