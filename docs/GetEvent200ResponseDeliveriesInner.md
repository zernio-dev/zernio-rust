# GetEvent200ResponseDeliveriesInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**account_id** | Option<**String**> |  | [optional]
**destination_id** | Option<**String**> |  | [optional]
**platform** | Option<**Platform**> |  (enum: metaads, googleads, linkedinads, tiktokads, openaiads, pinterestads, redditads, applovinads, microsoftads, xads, snapchatads, taboolaads, outbrainads, criteoads, spotifyads, quoraads, nextdoorads, adrollads, googleanalytics, klaviyo, attentive, impact, awin, campaignmanager360, tradedeskads, amazonads, hubspot, salesforce, mailchimp, customendpoint, ) | [optional]
**status** | Option<**Status**> | `dropped`: not sent; `errorCode` says why (`consent_denied` or `consent_missing`; Google also `click_expired` or `braid_one_per_click`). (enum: sent, retrying, failed, dropped) | [optional]
**attempt** | Option<**i32**> | Send attempt (1 = the first). | [optional]
**error** | Option<**String**> |  | [optional]
**error_code** | Option<**String**> |  | [optional]
**sent_at** | Option<**String**> |  | [optional]
**value_sent** | Option<**f64**> | The value this destination got, after its forwarding rule's `eventValues` or `valueOverride`. Null when it got none, and on sends before 2026-11-24. | [optional]
**currency_sent** | Option<**String**> | The currency sent with `valueSent`. | [optional]
**event_name_sent** | Option<**String**> | The event name this destination got when its forwarding rule's `eventNameMap` renamed the event. Null when it got the name the event arrived with, and on sends logged before Zernio recorded it. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


