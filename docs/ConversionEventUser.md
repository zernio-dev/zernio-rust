# ConversionEventUser

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**email** | Option<**String**> | Plaintext email, hashed server-side. A SHA-256 hex digest is passed on as it is. | [optional]
**phone** | Option<**String**> | Phone number, ideally E.164, hashed server-side. A SHA-256 hex digest is passed on as it is. | [optional]
**email_sha256** | Option<**String**> | The SHA-256 hex digest of the trimmed, lower-cased email, when you only have it hashed (GA4's `sha256_email_address`). Sent to every platform as it is, never hashed again. A plain `email` sent too wins. | [optional]
**phone_sha256** | Option<**String**> | The SHA-256 hex digest of the phone as `+` and digits (GA4's `sha256_phone_number`), never hashed again. Meta, Pinterest, Google and AppLovin hash digits only and may not match it. Not joined to site visits. A plain `phone` wins. | [optional]
**first_name** | Option<**String**> | Plaintext first name. Hashed server-side. | [optional]
**last_name** | Option<**String**> | Plaintext last name. Hashed server-side. | [optional]
**external_id** | Option<**String**> | Stable customer identifier (e.g. CRM user ID). Hashed server-side for Meta and Google. Sent as plaintext to LinkedIn (LinkedIn's Conversions API spec requires the raw value). Maximum effective list size on LinkedIn is 1.  | [optional]
**ip_address** | Option<**String**> | Client IP address. Sent plaintext (Meta, Pinterest, Reddit, OpenAI, Google Ads). | [optional]
**user_agent** | Option<**String**> | Client user-agent string. Sent plaintext (Meta, Pinterest, Reddit, OpenAI, Google Ads). | [optional]
**country** | Option<**String**> | ISO 3166-1 alpha-2 country code, e.g. 'us'. | [optional]
**city** | Option<**String**> | Meta advanced matching (ct). Plaintext city; normalized + SHA-256 hashed server-side. Meta only. | [optional]
**state** | Option<**String**> | Meta advanced matching (st). 2-letter ANSI for US; hashed server-side. Meta only. | [optional]
**zip** | Option<**String**> | Postal code. Meta advanced matching (zp; US uses first 5 digits; hashed server-side). Google Ads sends it plain in an address identifier with firstName, lastName and country, only when all four are present. | [optional]
**dob** | Option<**String**> | Meta advanced matching (db). YYYYMMDD; hashed server-side. Meta only. | [optional]
**gender** | Option<**String**> | Meta advanced matching (ge). 'f' or 'm'; hashed server-side. Meta only. | [optional]
**lead_id** | Option<**String**> | Meta lead ID from a Lead Ad submission, as a string. Required for Conversion Leads CRM events: send it with `actionSource: 'crm'` and `platformData: { event_source: 'crm', lead_event_source: '<CRM name>' }`. Forwarded unhashed to Meta's `user_data.lead_id`. Meta only.  | [optional]
**visitor_id** | Option<**String**> | The Zernio tag's visitor id, from the `_zid` cookie the tag sets on your site. Zernio adds the click ids and browser ids of that visit that the event lacks, before storing and forwarding it.  Without it, Zernio finds the visit by the `email`, `phone` or `externalId` the tag saw. Ids you send always win. Never sent to a platform. Read only by `POST /v1/events`, for a profile with a tracking site.  | [optional]
**click_ids** | Option<[**models::ConversionEventUserClickIds**](ConversionEventUserClickIds.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


