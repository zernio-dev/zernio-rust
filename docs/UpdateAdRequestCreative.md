# UpdateAdRequestCreative

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**promotion** | Option<**serde_json::Value**> | Not supported. Send null or omit the field, and set the Promotion on the ad in Ads Manager. Any object is rejected with 400 invalid_field_value.  Meta validates creative_sourcing_spec.promotion_metadata_spec on the create call and then discards it, so a Promotion set through the Marketing API never reaches the creative. Verified on 2026-09-11 across Graph v19.0 to v25.0 and every write path.  | [optional]
**creative_features** | Option<**std::collections::HashMap<String, Inner>**> | Meta Advantage+ creative enhancements. Map snake_case feature names to OPT_IN or OPT_OUT; Meta validates supported keys. On creation Zernio sends only the keys you name, so Meta's default applies to the rest; on PUT /v1/ads/{adId} omitted keys keep the creative's current value. Send OPT_OUT to switch an enhancement off.  auto_promotion_tag is an Advantage+ enhancement, not the Ads Manager Promotion setting. The deprecated standard_enhancements bundle (subcode 3858504) is a 400 before any Meta call. So is multi_advertiser: set multi-advertiser ads with the top-level multiAdvertiser field when creating an ad or a standalone creative.  (enum: OPT_IN, OPT_OUT) | [optional]
**message_extensions** | Option<[**Vec<models::MetaMessageExtensionsInner>**](MetaMessageExtensionsInner.md)> | Meta only. Rebuilds the creative with this messaging add-on and repoints the ad at it. A rebuild that does not send it keeps the add-on the creative already has. Returns 400 with `existingCreativeId` or on another network. | [optional]
**catalog_format** | Option<**CatalogFormat**> | Meta catalog template ads only. Rebuilds the creative with this `template_data.format_option` (same mapping as on create) and repoints the ad at the new creative.  Returns 400 on any other network, on a Meta ad without a catalog template creative, or with `existingCreativeId`. Copy or media fields return 422 on a catalog creative. (enum: single_image, carousel_images_multi_items, carousel_images_single_item, carousel_slideshows) | [optional]
**headline** | Option<**String**> | Meta and LinkedIn (TikTok has no headline slot) | [optional]
**long_headline** | Option<**String**> | Google Display only. Replaces the responsive display ad's long headline. | [optional]
**business_name** | Option<**String**> | Google Display only. Replaces the responsive display ad's business name. | [optional]
**square_image_url** | Option<**String**> | Google Display only. Uploaded as a new square (1:1) marketing image asset that replaces the current one. | [optional]
**body** | Option<**String**> | Primary text. On a Meta asset_feed creative it replaces the feed's only body option and the story text (422 when it has several: send `bodies`). Sent with `bodies`, it sets the story's fallback primary text (`link_data.message` or `video_data.message`) while `bodies` replaces the options. | [optional]
**bodies** | Option<**Vec<String>**> | Meta only. The primary text options of an asset_feed creative, one text per option in the order GET /v1/ads/{adId} returns them. Each replaces the option in its position and keeps its rule.  A different count returns 422, as does a single-text creative (send `body`). Add `body` to set the story's fallback text as well. | [optional]
**headlines** | Option<**Vec<String>**> | Meta only. Same as `bodies`, for the headline options (Meta `asset_feed_spec.titles`). Add `headline` to set the story's fallback title. Not the top-level Google `headlines`. | [optional]
**description** | Option<**String**> | Link description slot (Meta `link_data.description` / `video_data.link_description`, LinkedIn creative description). | [optional]
**descriptions** | Option<**Vec<String>**> | Meta only. Same as `bodies`, for the description options. Add `description` to set the story's fallback description. Not the top-level Google `descriptions`. | [optional]
**call_to_action** | Option<**String**> |  | [optional]
**link_url** | Option<**String**> |  | [optional]
**image_url** | Option<**String**> |  | [optional]
**video_url** | Option<**String**> |  | [optional]
**video_id** | Option<**String**> | Meta only. Reuse an already-uploaded ad video (from POST /v1/ads/videos or GET /v1/ads/videos) instead of re-uploading via videoUrl. | [optional]
**existing_creative_id** | Option<**String**> | Meta only. Repoint the ad at an existing library creative (from GET /v1/ads/creatives); all other creative fields are ignored. | [optional]
**lead_gen_form_id** | Option<**String**> | Meta only. Moves a lead ad to another instant form (from GET /v1/ads/lead-forms), keeping the rest of the creative. Returns 422 on an ad that does not open an instant form. | [optional]
**caption** | Option<**String**> | Meta only. The display link shown on link (image) ads, Meta link_data.caption. Returns 422 on video creatives and on asset feeds without a link. | [optional]
**call_to_action_link** | Option<**String**> | Meta only. The map location the `GET_DIRECTIONS` button opens, while the ad link stays as it is. Send it with `callToAction: GET_DIRECTIONS`.  - 400 with any other `callToAction`, with a value that is not an `fbgeo://` location, and on other networks. - 422 on video ads (their only link is the button, so change `linkUrl`), on lead ads, and on asset feed creatives that list their calls to action in the feed. - Required with `callToAction: GET_DIRECTIONS` on a full image creative (headline, body, callToAction, linkUrl, imageUrl), and on a partial edit of an image ad whose button has no location yet. Without it the request is a 400, and no other field of it reaches Meta.  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


