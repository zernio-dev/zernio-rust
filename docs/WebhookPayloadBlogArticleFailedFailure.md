# WebhookPayloadBlogArticleFailedFailure

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**reason** | **Reason** | - `not_published`: an hour after its publish time the platform still had it scheduled (a WordPress site whose WP-Cron did not run, for example). - `not_found`: the platform no longer has the article (deleted on the platform). - `platform_error`: for an hour after its publish time the platform answered errors when Zernio read the article. - `account_unavailable`: the account was disconnected, so Zernio could not read the article for an hour after its publish time.  (enum: not_published, not_found, platform_error, account_unavailable) | 
**message** | **String** | What happened, in a sentence. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


