# ConversionEvent

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**event_name** | **String** | Standard event name (Purchase, Lead, CompleteRegistration, AddToCart, InitiateCheckout, AddPaymentInfo, Subscribe, StartTrial, ViewContent, Search, Contact, SubmitApplication, Schedule) or a custom string. Custom strings work only on platforms that accept custom events: Meta, OpenAI Ads and Reddit.  Per-platform behavior:  - Meta: free-form; standard names match Meta's built-ins. - Google: ignored. The conversion action's category determines the type. - LinkedIn: ignored. The conversion rule's `type` is locked to the destination. - OpenAI Ads: a fixed subset (Purchase, Lead, AddToCart, ViewContent, InitiateCheckout, CompleteRegistration, Subscribe, StartTrial, Schedule) maps 1:1 onto OpenAI's own event-type enum. Anything else is sent as a custom event with the name preserved. - Reddit: Purchase, Lead, CompleteRegistration (SIGN_UP), AddToCart, AddToWishlist, ViewContent, Search and PageView (PAGE_VISIT) map onto Reddit's tracking types. Anything else is sent as a CUSTOM event with the name preserved.  | 
**event_time** | **i32** | When the conversion happened, in unix seconds. A time in milliseconds (10^11 or more) fails that event alone with `INVALID_EVENT_TIME` and a message giving the divisor, for example \"eventTime must be Unix seconds: 1750000000000 looks like milliseconds. Divide it by 1000.\"; the other events still go out. | 
**event_id** | **String** | Unique dedup key. Use the same eventId on pixel + CAPI to prevent double-counting. Mapped to:  - Meta: event_id. - Google: transactionId. - LinkedIn: eventId. LinkedIn deduplicates against Insight Tag events with the same eventId; the Insight Tag event wins when both arrive. - Reddit: `metadata.conversion_id` (Reddit's dedup key against Reddit Pixel events).  | 
**value** | Option<**f64**> | Conversion value in the specified currency. | [optional]
**currency** | Option<**String**> | ISO 4217 currency code. | [optional]
**user** | [**models::ConversionEventUser**](ConversionEventUser.md) |  | 
**items** | Option<[**Vec<models::ConversionEventItemsInner>**](ConversionEventItemsInner.md)> | Item-level detail for ecommerce events. | [optional]
**source_url** | Option<**String**> | URL where the conversion originated (used by Meta). | [optional]
**campaign** | Option<[**models::ConversionEventCampaign**](ConversionEventCampaign.md)> |  | [optional]
**consent** | Option<[**models::EventConsent**](EventConsent.md)> | This event's consent. Each signal given here wins over the request's `consent`. | [optional]
**action_source** | Option<**ActionSource**> | Where the conversion happened. Used by Meta. Google also requires an event source internally; omitting this field sends OTHER to Google. Send an explicit value for accurate origin reporting. `business_messaging` (Meta) marks an event from a WhatsApp, Messenger or Instagram Direct conversation and needs `messaging`. (enum: web, app, offline, crm, phone_call, system_generated, business_messaging) | [optional]
**messaging** | Option<[**models::ConversionEventMessaging**](ConversionEventMessaging.md)> |  | [optional]
**platform_data** | Option<**std::collections::HashMap<String, serde_json::Value>**> | Escape hatch for platform-specific fields we haven't normalized. On Meta, keys are shallow-merged into `custom_data` only: fields Zernio already builds (`value`, `currency`, `contents`, `num_items`) always win on collision, and `user_data` (hashed match keys) is never touched. Use first-class fields (e.g. `user.leadId`) for anything that must reach `user_data`.  | [optional]
**agent** | Option<[**models::EventAgent**](EventAgent.md)> | The AI agent behind the event. Stored with the event; see EventAgent for what each destination receives. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


