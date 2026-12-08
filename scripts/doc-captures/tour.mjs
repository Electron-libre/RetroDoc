// The review journey of a reader of the linkding docs, shot as stills and GIFs.
// CLIPS=find,read,wrong,correct,settle,after (default: all but settle, which calls the LLM). The sections are
// those of a linkding run.
import { launch, go, click, clickNav, moveTo, type, shot, record, pause, scrollTo, smoothScroll } from './lib.mjs';

const READER = '/domains/static-assets-and-infrastructure/webpage-content-extraction/view-bookmark-reader-mode';
const SNAPSHOTS = '/domains/bookmark-management/background-task-processing/process-pending-html-snapshots-on-startup';
const CHANGELOG = '/domains/static-assets-and-infrastructure/changelog-generation/generate-changelog';
// The debt filtered on low confidence, where the rows open their form in place.
const LOW = '/debt?kind=low_confidence';

const clips = (process.env.CLIPS ?? 'find,read,wrong,correct,after').split(',');
const { browser, page } = await launch();
// A chip by its label, the count of a filter chip after it.
const chip = label => `xpath///label[contains(@class,"chip")][normalize-space(.)="${label}" or starts-with(normalize-space(.), "${label} (")]`;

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
      await moveTo(page, '#debt-list .debt-item .section-actions a');
      await pause(900);
    });
    await shot(page, '02-debt-filtered');
    await go(page, '/debt');
    await shot(page, '02-debt');
  }

  if (clips.includes('read')) {
    await go(page, READER);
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
  }

  if (clips.includes('wrong')) {
    // Reviewed in place on the debt page: the save comes back to the list with the next item open.
    await go(page, LOW);
    await record(page, 'mark-wrong', async () => {
      await pause(500);
      await click(page, `.section-actions a[href*="review=${SNAPSHOTS}"]`);
      await page.waitForSelector('#review', { visible: true });
      await pause(900);
      await click(page, chip('Wrong'));
      await pause(500);
      await type(page, '#review textarea[name=comment]',
        'Pending snapshots are picked up at startup only when snapshots are enabled and background tasks are not turned off; otherwise they stay pending.', 22);
      await pause(400);
      await Promise.all([
        page.waitForNavigation({ waitUntil: 'networkidle0' }),
        click(page, '#review .actions button[type=submit]:not([name])'),
      ]);
      await pause(600);
      // Shot while the notice of the save is still shown: it fades after three seconds.
      await shot(page, '05-next-item');
      await pause(1600);
    });
  }

  if (clips.includes('correct')) {
    await go(page, CHANGELOG);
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
        'Before a release, a maintainer runs the changelog script. ' +
        'It reads every release published for linkding, writes one section per release with its name, its date and its notes, ' +
        'and saves them, newest first, as the changelog of the project.', { delay: 12 });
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
    await go(page, CHANGELOG + '#review');
    await scrollTo(page, '#review');
    await shot(page, '07-review-saved', { clip: '#review' });
  }

  if (clips.includes('settle')) {
    await go(page, READER);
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

  if (clips.includes('after')) {
    await go(page, '/debt');
    await record(page, 'debt-shrinks', async () => {
      await pause(800);
      await scrollTo(page, '#debt-fixed');
      await pause(2500);
      await click(page, 'xpath///details[contains(@class,"menu")]/summary[normalize-space(.)="Audit"]');
      await pause(700);
      await clickNav(page, 'details.menu[open] a[href="/audit"]');
      await pause(800);
      await scrollTo(page, 'xpath///h3[contains(.,"Human review")] | //strong[contains(.,"Human review")] | //*[normalize-space(.)="Human review"]');
      await pause(2500);
    }, { speed: 1.4 });
    await go(page, '/debt');
    await scrollTo(page, '#debt-fixed');
    await shot(page, '10-debt-fixed', { clip: '#debt-fixed' });
    await go(page, '/audit');
    await shot(page, '11-dashboard');
  }
} finally {
  await browser.close();
}
