// The cropped stills of the review walkthrough, shot once the reviews of tour.mjs are saved.
import { launch, go, shot, scrollTo } from './lib.mjs';
const { browser, page } = await launch();
const C = '/domains/bookmark-management/';
await go(page, C + 'favicon-and-preview-loading/schedule-missing-favicons#review'); await shot(page, '05-marked-wrong', { clip: '#review' });
await go(page, '/domains/authentication/user-login-and-logout/sign-in-with-oidc#review'); await shot(page, '07-review-saved', { clip: '#review' });
await go(page, C + 'bookmark-management/close-page#review'); await shot(page, '09-settled-saved', { clip: '#review' });
await go(page, '/debt'); await shot(page, '10-debt-fixed', { clip: '#debt-fixed' });
await go(page, '/audit'); await scrollTo(page, 'xpath///*[normalize-space(text())="Human review"]/..'); await shot(page, '11-human-review', { clip: 'xpath///*[normalize-space(text())="Human review"]/..' });
await browser.close();
