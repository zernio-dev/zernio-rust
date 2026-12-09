# WebhookPayloadBlogArticleFailed

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | Webhook event ID: the dedupe key, also sent as the X-Zernio-Event-Id header. | 
**profiles** | Option<[**Vec<models::WebhookProfilesInner>**](WebhookProfilesInner.md)> | The profiles this event belongs to, each with the externalId you set on it (null when none is set). Use it to route the event to your tenant without storing Zernio profile ids.  Present on every event tied to a profile, absent on events that belong to none. Events spanning several profiles (a post published to accounts of different profiles) list each once.  | [optional]
**test** | Option<**bool**> | Always true when present: only a sample sent by POST /v1/webhooks/test with an event carries it. Real deliveries never do. | [optional]
**truncated** | Option<**bool**> | Always true when present: the payload was over the delivery size limit (about 125 KB), so its longest text fields, such as an email body, were cut to fit. Fetch the full resource by its id for the cut text. | [optional]
**event** | **Event** |  (enum: blog.article.failed) | 
**article** | [**models::WebhookBlogArticle**](WebhookBlogArticle.md) |  | 
**account** | [**models::WebhookPayloadBlogArticlePublishedAccount**](WebhookPayloadBlogArticlePublishedAccount.md) |  | 
**profile_id** | Option<**String**> | The account's profile. Null when the account was disconnected. | 
**failure** | [**models::WebhookPayloadBlogArticleFailedFailure**](WebhookPayloadBlogArticleFailedFailure.md) |  | 
**timestamp** | **String** | UTC time at which Zernio generated this event (set once when the event payload is built, before delivery is queued). Retries and redeliveries keep the original value, so it reflects the event, not the delivery attempt. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


