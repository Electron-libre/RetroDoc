// The review journey of a reader of the linkding docs, shot as stills and GIFs.
// CLIPS=find,read,wrong,correct,settle,save-settled,after (default: all but settle and save-settled, which call
// the LLM and save its proposal). The sections are those of a linkding run.
import { launch, go, click, clickNav, moveTo, type, shot, record, pause, scrollTo, smoothScroll } from './lib.mjs';

const CLOSE = '/domains/bookmark-management/bookmark-management/close-page';
const FAVICONS = '/domains/bookmark-management/favicon-and-preview-loading/schedule-missing-favicons';
const OIDC = '/domains/authentication/user-login-and-logout/sign-in-with-oidc';

const clips = (process.env.CLIPS ?? 'find,read,wrong,correct,after').split(',');
const { browser, page } = await launch();
const chip = label => `xpath///label[contains(@class,"chip")][normalize-space(.)="${label}"]`;

try {
  if (clips.includes('find')) {
    await go(page, '/');
    await shot(page, '01-home');
    await record(page, 'find-the-debt', async () => {
      await pause(600);
      await clickNav(page, '.main-action a');
      await pause(900);
      await click(page, chip('Low confidence'));
      await page.waitForNetworkIdle();
      await pause(1200);
      await moveTo(page, '#debt-list .debt-item a');
      await pause(900);
    });
    await shot(page, '02-debt-filtered');
    await go(page, '/debt');
    await shot(page, '02-debt');
  }

  if (clips.includes('read')) {
    await go(page, CLOSE);
    await shot(page, '03-section');
    await record(page, 'read-a-section', async () => {
      await moveTo(page, 'xpath///strong[contains(.,"Confidence")]');
      await pause(1500);
      await click(page, 'xpath///summary[contains(.,"Technical details")]');
      await pause(500);
      await scrollTo(page, 'xpath///summary[contains(.,"Technical details")]');
      await pause(1500);
      await clickNav(page, 'details[open] a[href^="/code/"]');
      await pause(2000);
      await smoothScroll(page, 600, 1200);
      await pause(1200);
    });
    await go(page, '/code/bookmarks/views/bookmarks.py?lines=1-39');
    await shot(page, '04-code');
  }

  if (clips.includes('wrong')) {
    await go(page, FAVICONS);
    await record(page, 'mark-wrong', async () => {
      await pause(500);
      await click(page, 'p.section-actions a, a.button[href="#review"]');
      await pause(700);
      await click(page, chip('Wrong'));
      await pause(500);
      await type(page, '#review textarea[name=comment]',
        'Favicons are fetched only when background tasks are enabled, and a site with no favicon keeps none: not every bookmark ends up with one.', 22);
      await pause(400);
      await click(page, '#review .actions button[type=submit]:not([name])');
      await page.waitForSelector('#review .notice, #review [role=status]', { visible: true });
      await pause(1800);
    });
    await shot(page, '05-marked-wrong', { clip: '#review' });
  }

  if (clips.includes('correct')) {
    await go(page, OIDC);
    await shot(page, '06-technical-language');
    await record(page, 'correct-the-text', async () => {
      await pause(500);
      await click(page, 'a.button[href="#review"]');
      await pause(600);
      await click(page, chip('Validated'));
      await pause(700);
      await scrollTo(page, '#review textarea[name=narrative]');
      await click(page, '#review textarea[name=narrative]');
      await page.keyboard.down('Control'); await page.keyboard.press('a'); await page.keyboard.up('Control');
      await pause(300);
      await page.keyboard.type(
        'When the administrator turns on single sign-on, the login page offers a second way in. ' +
        'The bookmark owner picks it, signs in with the identity provider of their organisation, and comes back to linkding already logged in. ' +
        'Without single sign-on, the login page only asks for a username and a password.', { delay: 12 });
      await pause(1500);
      await scrollTo(page, '#narrative-preview');
      await pause(1500);
      await click(page, '#review .actions button[type=submit]:not([name])');
      await page.waitForNetworkIdle();
      await pause(1200);
      await smoothScroll(page, 0, 900);
      await pause(1500);
    }, { speed: 1.3 });
    await shot(page, '07-edited');
    await go(page, OIDC + '#review');
    await scrollTo(page, '#review');
    await shot(page, '07-review-saved', { clip: '#review' });
  }

  if (clips.includes('settle')) {
    await go(page, CLOSE);
    await record(page, 'settle-with-the-agent', async () => {
      await click(page, 'a.button[href="#review"]');
      await pause(600);
      await Promise.all([page.waitForNavigation({ waitUntil: 'domcontentloaded', timeout: 60000 }), click(page, 'form.settle button')]);
      await page.waitForSelector('section.proposal, .exchange .answer', { visible: true, timeout: 300000 });
      await pause(800);
      const proposal = await page.$('section.proposal');
      if (proposal) {
        await scrollTo(page, 'section.proposal');
        await pause(2500);
        await clickNav(page, 'section.proposal a.button');
        await scrollTo(page, '#review');
        await pause(2000);
      }
    }, { speed: 2 });
    await shot(page, '09-proposal-filled', { clip: '#review' });
    await go(page, '/ask');
    await shot(page, '08-ask-settling', { fullPage: true });
    if (await page.$('section.proposal')) await shot(page, '08-proposal', { clip: 'section.proposal' });
  }

  if (clips.includes('save-settled')) {
    // Saves the form the proposal filled, kept apart to look at the proposal first.
    // The ask session lives in the browser that settled; put the proposal it filled in the form again.
    await go(page, CLOSE);
    await page.evaluate(() => {
      const f = document.querySelector('#review form');
      f.querySelector('input[value=validated]').checked = true;
      f.querySelector('textarea[name=comment]').value = 'The section is essentially right but needs three corrections. The close page is a real, plain page with no effect on data — that holds. However it is reached right after saving a new bookmark (when the "close automatically" option is on), not after opening a bookmark in a new tab. And it is not open to guests: only a signed-in user can see it; anyone else is sent to sign in. The evidence lines quoted also point at the wrong place in the file. Once those are corrected the section can be relied on.';
      f.querySelector('textarea[name=description]').value = 'A signed-in bookmark owner lands on the close page after saving a new bookmark with the auto-close option enabled; it renders a simple page with no data changes.';
      f.querySelector('textarea[name=narrative]').value = 'After saving a new bookmark (when the "close automatically" option is enabled), the reader lands on a small close page that tells them the tab can be closed. It is a plain informational page with no data changes, shown only to a signed-in user.';
    });
    await click(page, '#review .actions button[type=submit]:not([name])');
    await page.waitForNetworkIdle();
    await pause(800);
    await shot(page, '09-settled-saved', { clip: '#review' });
  }

  if (clips.includes('after')) {
    await go(page, '/debt');
    await record(page, 'debt-shrinks', async () => {
      await pause(800);
      await scrollTo(page, '#debt-fixed');
      await pause(2500);
      await clickNav(page, 'nav a[href="/audit"]');
      await pause(800);
      await scrollTo(page, 'xpath///h3[contains(.,"Human review")] | //strong[contains(.,"Human review")] | //*[normalize-space(.)="Human review"]');
      await pause(2500);
    });
    await go(page, '/debt');
    await scrollTo(page, '#debt-fixed');
    await shot(page, '10-debt-fixed', { clip: '#debt-fixed' });
    await go(page, '/audit');
    await shot(page, '11-dashboard');
  }
} finally {
  await browser.close();
}
