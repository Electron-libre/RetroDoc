// The cropped stills of the review walkthrough, shot once the reviews of tour.mjs are saved.
import { launch, go, shot, scrollTo } from './lib.mjs';
const { browser, page } = await launch();
await go(page, '/domains/bookmark-management/background-task-processing/process-pending-html-snapshots-on-startup#review'); await shot(page, '05-marked-wrong', { clip: '#review' });
await go(page, '/domains/static-assets-and-infrastructure/changelog-generation/generate-changelog#review'); await shot(page, '07-review-saved', { clip: '#review' });
await go(page, '/debt'); await scrollTo(page, '#debt-fixed'); await shot(page, '10-debt-fixed', { clip: '#debt-fixed' });
await go(page, '/audit'); await scrollTo(page, 'xpath///*[normalize-space(text())="Human review"]/..'); await shot(page, '11-human-review', { clip: 'xpath///*[normalize-space(text())="Human review"]/..' });
await browser.close();
