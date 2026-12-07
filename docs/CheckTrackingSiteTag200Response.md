# CheckTrackingSiteTag200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**result** | **Result** | What the page shows:  - `tag`: the site's tag is in the page. - `tag-manager`: the page loads Google Tag Manager and the tag is not visible. It may be inside the container, which the page does not show. - `store-pixel`: a Shopify store whose tag runs in the app's web pixel, which the page does not show. - `missing`: none of these. - `unreachable`: the page did not load (see `failure`).  (enum: tag, tag-manager, store-pixel, missing, unreachable) | 
**url** | **String** | The page that was loaded. | 
**form** | Option<**Form**> | How the tag found is installed: the pasted line, the site's own path (`proxyPath`), its own subdomain, or a store app (Shopify, WordPress, Wix, Webflow). Null unless `result` is `tag`. (enum: script, own-path, own-subdomain, app, ) | 
**failure** | [**models::CheckTrackingSiteTag200ResponseFailure**](CheckTrackingSiteTag200ResponseFailure.md) |  | 
**tag_manager_ids** | **Vec<String>** | The Google Tag Manager containers the page loads (`GTM-XXXX`). | 
**published_containers** | Option<[**Vec<models::CheckTrackingSiteTag200ResponsePublishedContainersInner>**](CheckTrackingSiteTag200ResponsePublishedContainersInner.md)> | Only when `result` is `tag-manager`: up to three of those containers, with whether their published version holds this site's tag. `holdsTag` is null when the container could not be read. Unpublished changes are not visible. | [optional]
**platform** | Option<**String**> | What the site is built with (shopify, webflow, wix, squarespace, framer, highlevel, wordpress, nextjs, lovable, vite), when recognized. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


