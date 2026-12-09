# \AdAudiencesApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**add_users_to_ad_audience**](AdAudiencesApi.md#add_users_to_ad_audience) | **POST** /v1/ads/audiences/{audienceId}/users | Add users to audience
[**create_ad_audience**](AdAudiencesApi.md#create_ad_audience) | **POST** /v1/ads/audiences | Create custom audience
[**delete_ad_audience**](AdAudiencesApi.md#delete_ad_audience) | **DELETE** /v1/ads/audiences/{audienceId} | Delete custom audience
[**get_ad_audience**](AdAudiencesApi.md#get_ad_audience) | **GET** /v1/ads/audiences/{audienceId} | Get audience details
[**get_meta_saved_audience**](AdAudiencesApi.md#get_meta_saved_audience) | **GET** /v1/ads/saved-audiences/{savedAudienceId} | Read a Meta saved audience
[**list_ad_audiences**](AdAudiencesApi.md#list_ad_audiences) | **GET** /v1/ads/audiences | List custom audiences
[**list_meta_saved_audiences**](AdAudiencesApi.md#list_meta_saved_audiences) | **GET** /v1/ads/saved-audiences | List Meta saved audiences
[**remove_users_from_ad_audience**](AdAudiencesApi.md#remove_users_from_ad_audience) | **DELETE** /v1/ads/audiences/{audienceId}/users | Remove users from audience
[**replace_ad_audience_companies**](AdAudiencesApi.md#replace_ad_audience_companies) | **POST** /v1/ads/audiences/{audienceId}/companies | Replace audience companies
[**update_ad_audience**](AdAudiencesApi.md#update_ad_audience) | **PUT** /v1/ads/audiences/{audienceId} | Update an audience



## add_users_to_ad_audience

> models::AddUsersToAdAudience200Response add_users_to_ad_audience(audience_id, add_users_to_ad_audience_request)
Add users to audience

Uploads people to a customer list audience. Send each match key in plaintext or already SHA-256 hashed (64 hex characters): plaintext is normalized and hashed server-side, a hash is sent as is. Max 10,000 users per request.  ### Hashing it yourself  Hash the normalized value, or it will not match: email trimmed and lowercased; first and last name lowercased without punctuation; `birthYear` as `YYYY`, `birthMonth` and `birthDay` as two digits; `gender` as `m` or `f`; `country` as a lowercase ISO 3166-1 alpha-2 code; `xHandle` lowercased without the `@`.  Phone is the one key the platforms disagree on: Meta hashes the digits with the country code and no `+` (`14155551234`), Google wants E.164 with the `+` (`+14155551234`). Send phones in plaintext to match on both; a hashed phone is sent unchanged to each platform.  ### Which keys each platform uses  | Platform | Keys used | |---|---| | Meta | every key except `xHandle` | | Google | `email`, `phone`, and the address (`firstName`, `lastName`, `country`, `zip`) when all four are present with `country` and `zip` in plaintext | | X | `email`, `xHandle` | | TikTok, LinkedIn, Pinterest, Reddit, Microsoft Ads | `email` |  Keys a platform does not use are ignored. A row with none of the keys that platform uses counts in `numInvalid`.  Microsoft Ads only accepts uploads once the ad account has accepted Microsoft's Customer Match terms in Microsoft Advertising (Tools > Audiences). Zernio never accepts them for you. Until then an upload answers 400 `custom_audience_terms_not_accepted` with a hint.  ### Large lists  Send lists over 10,000 people as several requests to the same audience: each one adds to it.  - **TikTok and Pinterest**: the first upload creates the audience on the platform, later uploads add to it. TikTok allows 24 updates per audience per day. - **LinkedIn**: a list created from 2026-11-24 receives the emails right away, 5,000 per LinkedIn call, and LinkedIn matches them within 48 hours. - **LinkedIn lists created before 2026-11-24**, or by a connection made before then that was not reconnected, take a list as one file: Zernio keeps the hashed emails and uploads the whole list about a minute after the requests stop (every 15 minutes while they keep coming). - **LinkedIn limits**: such a list holds at most 300,000 contacts (more returns 422 and changes nothing).  ### Reddit  - Duplicates are sent once, and the upload goes out in batches of 2,500. - A request where no row has an email is a 400. - Reddit audiences need the `redditads` connection, not the Reddit posting account (422).  ### Audience types  customer_list only. A LinkedIn `company_list` audience takes company rows, not people: send those to `POST /v1/ads/audiences/{audienceId}/companies`. This endpoint 422s for every other audience type. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**audience_id** | **String** | The Zernio audience id (the id field of GET /v1/ads/audiences), not the platform segment id. | [required] |
**add_users_to_ad_audience_request** | [**AddUsersToAdAudienceRequest**](AddUsersToAdAudienceRequest.md) |  | [required] |

### Return type

[**models::AddUsersToAdAudience200Response**](addUsersToAdAudience_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_ad_audience

> models::CreateAdAudience201Response create_ad_audience(create_ad_audience_request)
Create custom audience

Creates a custom audience from a customer list, website visitors, a lookalike, or people who engaged with your content.  ### Audience types by platform  - `customer_list`: Meta, Google, X, LinkedIn, TikTok, Pinterest, Reddit, Snapchat and Microsoft Ads. - `website` (pixel/tag visitors): Meta, TikTok, Pinterest, Google, Reddit and Microsoft Ads. - `lookalike`: Meta, TikTok, Pinterest and Google (Reddit's API cannot create one). - `meta_engagement`: Meta-only. - `tiktok_engagement`: TikTok-only. - `pinterest_engagement`: Pinterest-only. - `company_list`, `engagement` and `website_retargeting`: LinkedIn-only.  A type sent to a platform that does not support it is a 422 `FEATURE_NOT_AVAILABLE`. Reddit audience names need at least 3 characters.  ### Per-platform rules for `website`  - Meta: `pixelId` required, `retentionDays` 1-180, optional `urlContains` or raw `rule`. `event` is not accepted. - TikTok: `pixelId` required, `retentionDays` one of 7, 14, 30, 60, 90, 180. `event` is a TikTok pixel event (see below), optional `urlContains`. - Pinterest: `pixelId` is the Pinterest tag id, `retentionDays` 1-540, optional `event` (e.g. `checkout`, `addtocart`). Pinterest matches URLs exactly, so `urlContains` is a 400 there. - Google: no `pixelId` (the account's Google tag is used), `retentionDays` 1-540, `urlContains` defaults to `/` (all visitors). Built as a rule-based user list with prepopulation requested. - Reddit: `pixelId` is the Reddit pixel id, `retentionDays` 1-90. `event` is a Reddit conversion event (see below); any other value is sent as a custom event name. `urlContains` and `rule` are a 400. - Microsoft Ads: `pixelId` is the numeric UET tag id, `retentionDays` 1-180, optional `urlContains` (default `/`, every page). Built as a remarketing list with a page-visitors rule. `event` and `rule` are a 400.  TikTok pixel events: `PAGE BROWSE` (default), `CLICK BUTTON`, `PIXEL SUBMIT FORM`, `CONTACT`, `DOWNLOAD`, `PIXEL ADD PAYMENT INFO`, `COMPLETE PAYMENT`, `INITIATE CHECKOUT`, `COMPLETE REGISTRATION`, `PRODUCT DETAIL PAGE BROWSE`, `PIXEL SEARCH`, `PIXEL ADD TO CART`, `PLACE AN ORDER`, `PIXEL ADD TO WISHLIST`, `PIXEL SUBSCRIBE`.  Reddit conversion events: `PAGE_VISIT` (default), `VIEW_CONTENT`, `SEARCH`, `ADD_TO_CART`, `ADD_TO_WISHLIST`, `PURCHASE`, `LEAD`, `SIGN_UP`.  ### Per-platform rules for `lookalike`  - Meta: `ratio` (0.01-0.20). - Pinterest: `ratio` in whole percents (0.01-0.10) and `country` US, CA or GB. - TikTok and Google: `size` (narrow, balanced, broad) instead of `ratio`. TikTok needs a seed with at least 1,000 matched people.  ### Saved targeting  `saved_targeting` stores a reusable TargetingSpec (no member upload, no adAccountId) that you reference later via `savedTargetingId` on `POST /v1/ads/create`.  ### How the audience gets filled  - `customer_list` is created empty. Add members with `POST /v1/ads/audiences/{audienceId}/users`. On TikTok and Pinterest the audience is provisioned lazily on that first upload (until then its status is `pending`). On Microsoft Ads members stay 30 days unless you set `retentionDays` (1-390, or -1 for no expiry). - `company_list` is filled AT CREATION from the `companies` array below, which is required. To change the list afterwards, send the new full list to `POST /v1/ads/audiences/{audienceId}/companies` (a replace, not a merge). The `/users` endpoint rejects these audiences with a 422. - `website`, `website_retargeting`, `engagement`, `meta_engagement`, `tiktok_engagement`, `pinterest_engagement` and `lookalike` fill themselves from the pixel, engagement source or seed audience you point them at. They take no member upload at all.  Create is not idempotent, never auto-retry. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_ad_audience_request** | [**CreateAdAudienceRequest**](CreateAdAudienceRequest.md) |  | [required] |

### Return type

[**models::CreateAdAudience201Response**](createAdAudience_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_ad_audience

> models::DeleteAccountGroup200Response delete_ad_audience(audience_id, stage)
Delete custom audience

Removes a custom audience from its ad platform (archiving it where the platform does not delete).  Removes the audience on its ad platform, then deletes the Zernio record.  ### By platform  - Deleted: Meta, Google, TikTok, LinkedIn list and engagement segments, X, Reddit, Snapchat and Microsoft Ads. - Archived (how those platforms remove them): Pinterest audiences and LinkedIn `website_retargeting` segments. - Local only: `saved_targeting` audiences exist only on Zernio, so only the local record is removed.  Google Ads does not allow removing lookalike lists through its API, so those return 422 `FEATURE_NOT_AVAILABLE`. A list Google keeps read-only (a Google system list, or a list another account shares with this one) returns the same 422.  A Google list made in Google Ads is deleted the same way: list its ad account (GET /v1/ads/audiences) and send its `id` or its Google list id.  With `stage: true`, the staged change shows the audience's live name, so the person who confirms sees which list goes.  ### Google lists still in use  Google cannot bring a removed user list back through its API, so a Google list that is still used is not removed. A use is a campaign or ad group that includes or excludes the list, an Audience that includes or excludes it, or a combined list built from it.  - Such a list returns 409 `audience_in_use`, at staging and again when a staged delete is confirmed. - `details.uses` lists each use (at most 100): `kind` (`campaign`, `ad_group`, `audience` or `combined_list`), `id`, `name`, `mode` (`include` or `exclude`), and for an ad group its `campaign`. `details.useCount` counts them all. - Remove the list from those first, or close it instead (PUT /v1/ads/audiences/{audienceId} with `membershipStatus: closed`), which can be undone. - If the check fails, nothing is removed: 502 `platform_api_error` (or Google's 503) when Google does not answer, 429 on a Google rate limit, and Google's own refusal (for example a permission error) as Google gave it.  ### Failures and retries  If the platform refuses, the error is returned and the Zernio record is kept, so a retry is safe. An audience the platform no longer has counts as removed. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**audience_id** | **String** | The Zernio audience id (the id field of GET /v1/ads/audiences). For a Google Ads user list, its Google list id (`platformAudienceId`, the id campaign targeting takes) works too, once GET /v1/ads/audiences has listed its ad account. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |

### Return type

[**models::DeleteAccountGroup200Response**](deleteAccountGroup_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_audience

> models::GetAdAudience200Response get_ad_audience(audience_id)
Get audience details

Shows a custom audience's details, including its latest data from the ad platform when available.  Returns the Zernio audience record and fresh data from the ad platform where Zernio reads it (Meta, Google Ads, Microsoft Ads and Snapchat). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**audience_id** | **String** | The Zernio audience id (the id field of GET /v1/ads/audiences). For a Google Ads user list, its Google list id (`platformAudienceId`, the id campaign targeting takes) works too, once GET /v1/ads/audiences has listed its ad account. | [required] |

### Return type

[**models::GetAdAudience200Response**](getAdAudience_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_meta_saved_audience

> models::GetMetaSavedAudience200Response get_meta_saved_audience(saved_audience_id, account_id, ad_account_id)
Read a Meta saved audience

Reads one saved audience of a Meta ad account, including the targeting spec it holds.  Meta's SavedAudience node does not say which ad account owns it, so the audience is looked up in the named ad account's `GET /act_X/saved_audiences` (up to 1,000 saved audiences). An id that is not on that ad account answers 404.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**saved_audience_id** | **String** | Meta saved audience id. | [required] |
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**ad_account_id** | **String** | Meta ad account id (act_<n>) that holds the saved audience. | [required] |

### Return type

[**models::GetMetaSavedAudience200Response**](getMetaSavedAudience_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_audiences

> models::ListAdAudiences200Response list_ad_audiences(account_id, ad_account_id, platform, r#type)
List custom audiences

Lists the custom audiences in an ad account so you can reuse them for targeting.  Supports Meta, Google, TikTok, Pinterest, LinkedIn, X, Reddit, Snapchat and Microsoft Ads.  On Reddit, `size` is the lower bound of Reddit's matched-users range, and `status` is `too_small` while the list has matched fewer than 1,000 people.  On Google Ads, every user list the account can change has an `id`, also a list made in Google Ads. The first listing stores it in Zernio, so GET, PUT and DELETE /v1/ads/audiences/{audienceId} take it.  `platformAudienceId` is the Google list id, the id campaign targeting takes (`audienceInclude`, `audienceExclude`), and those routes take it too.  A list Google keeps read-only (a Google system list, or a list another account shares with this one) has `id: null`.  The exception is a list Zernio stored under another ad account of the same connection (made under a manager and shared into this customer): it has that row's `id`, and a write through it changes the list in the ad account that owns it. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Account ID | [required] |
**ad_account_id** | **String** | Platform ad account ID | [required] |
**platform** | Option<**String**> |  |  |
**r#type** | Option<**String**> | Filter to one audience type. `saved_targeting` returns stored TargetingSpec audiences and needs no adAccountId; the other types keep only the platform audiences of that type (an empty list when the platform has none). Meta ENGAGEMENT audiences are `meta_engagement`. |  |

### Return type

[**models::ListAdAudiences200Response**](listAdAudiences_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_meta_saved_audiences

> models::ListMetaSavedAudiences200Response list_meta_saved_audiences(account_id, ad_account_id, limit, after)
List Meta saved audiences

Lists the saved audiences of a Meta ad account, read live from Meta (`GET /act_X/saved_audiences`).  These are Meta's own saved audiences, the ones made in Ads Manager, not the Zernio `saved_targeting` audiences of `/v1/ads/audiences`. Meta's Marketing API exposes saved audiences read-only: they are created, edited and deleted in Ads Manager.  To target an ad set at a saved audience, send its `targeting` as `rawTargeting` on `POST /v1/ads/create`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**ad_account_id** | **String** | Meta ad account id (act_<n>). | [required] |
**limit** | Option<**i32**> | Rows per page |  |[default to 25]
**after** | Option<**String**> | Cursor from paging.after of the previous page. |  |

### Return type

[**models::ListMetaSavedAudiences200Response**](listMetaSavedAudiences_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_users_from_ad_audience

> models::RemoveUsersFromAdAudience200Response remove_users_from_ad_audience(audience_id, add_users_to_ad_audience_request)
Remove users from audience

Removes people from a customer list audience on Meta, Google Ads, TikTok, LinkedIn, Pinterest, X, Reddit, Snapchat or Microsoft Ads. Same body as `POST /v1/ads/audiences/{audienceId}/users`: plaintext keys are normalized and SHA-256 hashed exactly like an upload and hashed keys are sent as is, so a row removes the person it added.  - customer_list audiences only. Every other audience type returns 422, and a network without audiences returns 422 with code `feature_not_available`. - Max 10,000 users per request. The platform applies the removal asynchronously, so the audience size does not drop immediately. - TikTok, LinkedIn, Pinterest and Reddit match on email only: a row without an email counts in `invalid`, and a request with no email at all returns 400. X matches on email and `xHandle`, Google on email, phone and name with address, and Snapchat on email and phone, like the upload. - TikTok refuses a removal that would leave the audience under 1,000 people. - LinkedIn removes them right away. On a list created before 2026-11-24, Zernio removes them from the list it keeps and uploads what is left about a minute later. - `invalidEntrySamples` is filled on Meta only. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**audience_id** | **String** | The Zernio audience id (the id field of GET /v1/ads/audiences), not the platform segment id. | [required] |
**add_users_to_ad_audience_request** | [**AddUsersToAdAudienceRequest**](AddUsersToAdAudienceRequest.md) |  | [required] |

### Return type

[**models::RemoveUsersFromAdAudience200Response**](removeUsersFromAdAudience_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## replace_ad_audience_companies

> models::ReplaceAdAudienceCompanies200Response replace_ad_audience_companies(audience_id, replace_ad_audience_companies_request)
Replace audience companies

Upload the company rows of a LinkedIn `company_list` audience (account-based marketing). LinkedIn-only, every other platform returns 422.  The initial list is sent with `companies` on `POST /v1/ads/audiences`; this endpoint is for every change after that.  ### Send the full list every time  A LinkedIn audience segment holds exactly one uploaded list, so the list you send here REPLACES the segment's list instead of being appended to it. Always send the full set of companies.  LinkedIn returns only the identifier of the uploaded file, never its rows, so the merge cannot be done for you. Keep the source list on your side.  ### How the matching behaves  - Rows are plain text (not hashed), matched against LinkedIn's own company graph. - Matching is asynchronous: LinkedIn takes up to 48h for a new audience and up to 24h for a later update, and the audience stays `processing` meanwhile. - LinkedIn does not document how quickly companies dropped from the list stop being targeted, so treat removals as eventual rather than immediate. - LinkedIn recommends at least 1,000 companies for a usable match rate, and caps a list at 300,000. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**audience_id** | **String** | The Zernio audience id (the id field of GET /v1/ads/audiences), not the platform segment id. | [required] |
**replace_ad_audience_companies_request** | [**ReplaceAdAudienceCompaniesRequest**](ReplaceAdAudienceCompaniesRequest.md) |  | [required] |

### Return type

[**models::ReplaceAdAudienceCompanies200Response**](replaceAdAudienceCompanies_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_audience

> models::CreateAdAudience201Response update_ad_audience(audience_id, update_ad_audience_request)
Update an audience

Renames or redescribes an audience, replaces a saved targeting audience's rules, or changes the rules of a Google Ads website or combined list.  ### `saved_targeting` audiences  They accept `name`, `description`, and `spec`. `spec` is a full replacement (no merge), Zernio-only, with no platform call.  Ads already created from a saved_targeting audience are unaffected: they snapshot the targeting at creation.  ### Platform audiences (uploaded/website/lookalike)  - They accept `name` and `description` (and `membershipStatus` on Google Ads user lists, below), updated on the platform first and then mirrored locally. - `spec` returns 400 for them. Google Ads website and combined lists take their own rule fields (below). - Meta and Google Ads update them; other platforms return 501.  ### Google Ads user lists  - A list made in Google Ads is updated the same way: list its ad account (GET /v1/ads/audiences) and send its `id` or its Google list id. - A name another list of the account already uses returns 400 on `name`. - A list Google keeps read-only (a Google system list, a list another account shares with this one, a lookalike list) returns 422 `feature_not_available`. - `membershipStatus` closes (`closed`) or reopens (`open`) the list. A closed list gains no new members and cannot be used for targeting, and it can be reopened, unlike a delete. - Google says campaigns and ad groups that target a closed list may stop serving. - Other platforms return 422 `feature_not_available` on `membershipStatus`, and a `saved_targeting` audience 400.  ### Google Ads list rules  GET /v1/ads/audiences/{audienceId} shows the current rules in `platformData.websiteRule` and `platformData.combinedListRules`. Each field below is the full new value: the list gets exactly what you send.  - **Website (rule-based) list:** `urlContains` is the set of URL rules. A visitor of a page whose URL contains any one of them joins. `[]` or `null` makes it all visitors. - `retentionDays` (1-540) is how long a visitor stays. If you send only one of `urlContains` and `retentionDays`, the other stays as it is. - Example: `{ \"urlContains\": [\"pricing\", \"signup\"], \"retentionDays\": 90 }`. - A rule with conditions `urlContains` cannot express (custom events, several conditions in one rule, rules that must all match, exclusions) returns 422 on `urlContains`, so nothing is dropped. `retentionDays` alone still works: it keeps every condition and changes only the windows. - If the rules keep visitors for different numbers of days, send `retentionDays` with `urlContains`. - **Combined (logical) list:** `combinedListRules` is the set of rules. Each rule has an `operator` (`any`, `all` or `none`) and the Google list ids it applies to. A person must match every rule to be a member. - To take a list out of a combined list (for example, before you delete it), send the rules without it. - Lists Google does not have, or the list itself, return 400 on `combinedListRules`, with one entry per list in `details.errors`. - A rule field on Meta returns 422. A website field on a combined list, or `combinedListRules` on a website list, returns 400. - A field Google refuses returns 400 `invalid_field_value` on that field, with Google's reason. - Google does not document whether a list keeps its members after a rule change. It may count them again from the new rule.  With `stage: true`, the staged change shows the audience's live name and description as the values the update replaces. For a Google list, it also shows the live `membershipStatus` and the live `urlContains`, `retentionDays` or `combinedListRules`, and keeps Google's full rule in `googleRule`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**audience_id** | **String** | The Zernio audience id (the id field of GET /v1/ads/audiences). For a Google Ads user list, its Google list id (`platformAudienceId`, the id campaign targeting takes) works too, once GET /v1/ads/audiences has listed its ad account. | [required] |
**update_ad_audience_request** | [**UpdateAdAudienceRequest**](UpdateAdAudienceRequest.md) |  | [required] |

### Return type

[**models::CreateAdAudience201Response**](createAdAudience_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

