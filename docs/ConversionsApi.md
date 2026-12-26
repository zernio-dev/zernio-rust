# \ConversionsApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**add_ad_conversion_associations**](ConversionsApi.md#add_ad_conversion_associations) | **POST** /v1/ads/conversions/destinations/{destinationId}/associations | Associate campaigns
[**add_conversion_associations**](ConversionsApi.md#add_conversion_associations) | **POST** /v1/accounts/{accountId}/conversion-destinations/{destinationId}/associations | Associate campaigns
[**adjust_conversions**](ConversionsApi.md#adjust_conversions) | **POST** /v1/ads/conversions/adjustments | Adjust uploaded conversions
[**check_tracking_site_hostname**](ConversionsApi.md#check_tracking_site_hostname) | **POST** /v1/tracking-sites/{siteId}/hostname-check | Check a tracking site's custom subdomain now
[**check_tracking_site_proxy**](ConversionsApi.md#check_tracking_site_proxy) | **POST** /v1/tracking-sites/{siteId}/proxy-check | Check a tracking site's own-domain path
[**check_tracking_site_tag**](ConversionsApi.md#check_tracking_site_tag) | **POST** /v1/tracking-sites/{siteId}/tag-check | Check the tag on a tracking site's homepage
[**create_ad_conversion_destination**](ConversionsApi.md#create_ad_conversion_destination) | **POST** /v1/ads/conversions/destinations | Create a conversion destination
[**create_ad_custom_conversion**](ConversionsApi.md#create_ad_custom_conversion) | **POST** /v1/ads/conversions/custom-conversions | Create custom conversion
[**create_conversion_action**](ConversionsApi.md#create_conversion_action) | **POST** /v1/ads/conversions/actions | Create conversion action
[**create_conversion_destination**](ConversionsApi.md#create_conversion_destination) | **POST** /v1/accounts/{accountId}/conversion-destinations | Create a conversion destination
[**create_custom_conversion_goal**](ConversionsApi.md#create_custom_conversion_goal) | **POST** /v1/ads/conversions/custom-goals | Create a custom conversion goal
[**create_event_destination**](ConversionsApi.md#create_event_destination) | **POST** /v1/events/destinations | Add an event destination
[**create_facebook_dataset**](ConversionsApi.md#create_facebook_dataset) | **POST** /v1/facebook/dataset | Get the Page dataset for Messenger events
[**create_forwarding_rule**](ConversionsApi.md#create_forwarding_rule) | **POST** /v1/events/forwarding-rules | Add a forwarding rule
[**create_tracking_site**](ConversionsApi.md#create_tracking_site) | **POST** /v1/tracking-sites | Turn on server-side tracking for a website
[**delete_ad_conversion_destination**](ConversionsApi.md#delete_ad_conversion_destination) | **DELETE** /v1/ads/conversions/destinations/{destinationId} | Delete a conversion destination
[**delete_conversion_destination**](ConversionsApi.md#delete_conversion_destination) | **DELETE** /v1/accounts/{accountId}/conversion-destinations/{destinationId} | Delete a conversion destination
[**delete_event_destination**](ConversionsApi.md#delete_event_destination) | **DELETE** /v1/events/destinations/{destinationId} | Remove an event destination
[**delete_forwarding_rule**](ConversionsApi.md#delete_forwarding_rule) | **DELETE** /v1/events/forwarding-rules/{ruleId} | Remove a forwarding rule
[**delete_tracking_site**](ConversionsApi.md#delete_tracking_site) | **DELETE** /v1/tracking-sites/{siteId} | Delete a tracking site
[**get_ad_conversion_destination**](ConversionsApi.md#get_ad_conversion_destination) | **GET** /v1/ads/conversions/destinations/{destinationId} | Get a conversion destination
[**get_ad_conversion_metrics**](ConversionsApi.md#get_ad_conversion_metrics) | **GET** /v1/ads/conversions/destinations/{destinationId}/metrics | Get attribution metrics
[**get_conversion_destination**](ConversionsApi.md#get_conversion_destination) | **GET** /v1/accounts/{accountId}/conversion-destinations/{destinationId} | Get a conversion destination
[**get_conversion_metrics**](ConversionsApi.md#get_conversion_metrics) | **GET** /v1/accounts/{accountId}/conversion-destinations/{destinationId}/metrics | Get attribution metrics
[**get_conversion_paths**](ConversionsApi.md#get_conversion_paths) | **GET** /v1/events/paths | List the touch paths that lead to conversions
[**get_conversions_quality**](ConversionsApi.md#get_conversions_quality) | **GET** /v1/ads/conversions/quality | Get Event Match Quality
[**get_event**](ConversionsApi.md#get_event) | **GET** /v1/events/{eventId} | Get one stored event and its deliveries
[**get_events_accuracy**](ConversionsApi.md#get_events_accuracy) | **GET** /v1/events/accuracy | Get delivery accuracy per destination
[**get_events_overview**](ConversionsApi.md#get_events_overview) | **GET** /v1/events/overview | Get today's tracking overview
[**get_events_overview_daily**](ConversionsApi.md#get_events_overview_daily) | **GET** /v1/events/overview/daily | Get daily tracking figures
[**get_ltv_cohorts**](ConversionsApi.md#get_ltv_cohorts) | **GET** /v1/events/ltv | Get buyer cohorts by first purchase month and first channel
[**get_survey_answers**](ConversionsApi.md#get_survey_answers) | **GET** /v1/events/survey | Get post-purchase survey answers
[**get_tracking_site**](ConversionsApi.md#get_tracking_site) | **GET** /v1/tracking-sites/{siteId} | Get a tracking site
[**get_tracking_site_dns_setup**](ConversionsApi.md#get_tracking_site_dns_setup) | **GET** /v1/tracking-sites/{siteId}/dns-setup | Get a one-click DNS setup link for a tracking site
[**install_tracking_site_with_tag_manager**](ConversionsApi.md#install_tracking_site_with_tag_manager) | **POST** /v1/tracking-sites/{siteId}/tag-manager | Install a tracking site's tag through Google Tag Manager
[**link_tracking_site_ad_account**](ConversionsApi.md#link_tracking_site_ad_account) | **POST** /v1/tracking-sites/ad-accounts/link | Send a profile's conversions to an ad account
[**list_ad_conversion_associations**](ConversionsApi.md#list_ad_conversion_associations) | **GET** /v1/ads/conversions/destinations/{destinationId}/associations | List associated campaigns
[**list_ad_conversion_destinations**](ConversionsApi.md#list_ad_conversion_destinations) | **GET** /v1/ads/conversions/destinations | List conversion destinations
[**list_ad_conversion_goals**](ConversionsApi.md#list_ad_conversion_goals) | **GET** /v1/ads/conversions/goals | List account conversion goals
[**list_ad_custom_conversions**](ConversionsApi.md#list_ad_custom_conversions) | **GET** /v1/ads/conversions/custom-conversions | List custom conversions
[**list_conversion_actions**](ConversionsApi.md#list_conversion_actions) | **GET** /v1/ads/conversions/actions | List conversion actions
[**list_conversion_associations**](ConversionsApi.md#list_conversion_associations) | **GET** /v1/accounts/{accountId}/conversion-destinations/{destinationId}/associations | List associated campaigns
[**list_conversion_destinations**](ConversionsApi.md#list_conversion_destinations) | **GET** /v1/accounts/{accountId}/conversion-destinations | List conversion destinations
[**list_custom_conversion_goals**](ConversionsApi.md#list_custom_conversion_goals) | **GET** /v1/ads/conversions/custom-goals | List custom conversion goals
[**list_event_destinations**](ConversionsApi.md#list_event_destinations) | **GET** /v1/events/destinations | List event destinations
[**list_event_names**](ConversionsApi.md#list_event_names) | **GET** /v1/events/names | List stored event names
[**list_events**](ConversionsApi.md#list_events) | **GET** /v1/events | List stored events
[**list_forwarding_rules**](ConversionsApi.md#list_forwarding_rules) | **GET** /v1/events/forwarding-rules | List forwarding rules
[**list_tag_manager_containers**](ConversionsApi.md#list_tag_manager_containers) | **GET** /v1/tracking-sites/tag-manager-containers | List Google Tag Manager containers
[**list_tracking_site_ad_accounts**](ConversionsApi.md#list_tracking_site_ad_accounts) | **GET** /v1/tracking-sites/ad-accounts | List a profile's ad accounts that can receive conversions
[**list_tracking_site_ad_clicks**](ConversionsApi.md#list_tracking_site_ad_clicks) | **GET** /v1/tracking-sites/{siteId}/ad-clicks | List a tracking site's ad clicks by platform
[**list_tracking_site_recent_hits**](ConversionsApi.md#list_tracking_site_recent_hits) | **GET** /v1/tracking-sites/{siteId}/recent-hits | List a tracking site's latest hits
[**list_tracking_site_seen_events**](ConversionsApi.md#list_tracking_site_seen_events) | **GET** /v1/tracking-sites/{siteId}/seen-events | List unmapped events seen on a tracking site
[**list_tracking_sites**](ConversionsApi.md#list_tracking_sites) | **GET** /v1/tracking-sites | List tracking sites
[**remove_ad_conversion_associations**](ConversionsApi.md#remove_ad_conversion_associations) | **DELETE** /v1/ads/conversions/destinations/{destinationId}/associations | Remove associated campaigns
[**remove_conversion_associations**](ConversionsApi.md#remove_conversion_associations) | **DELETE** /v1/accounts/{accountId}/conversion-destinations/{destinationId}/associations | Remove associated campaigns
[**remove_custom_conversion_goal**](ConversionsApi.md#remove_custom_conversion_goal) | **DELETE** /v1/ads/conversions/custom-goals/{goalId} | Remove a custom conversion goal
[**restate_event**](ConversionsApi.md#restate_event) | **PATCH** /v1/events/{eventId} | Change a stored event's value
[**retract_event**](ConversionsApi.md#retract_event) | **DELETE** /v1/events/{eventId} | Retract a stored event
[**retry_tracking_site_install**](ConversionsApi.md#retry_tracking_site_install) | **POST** /v1/tracking-sites/{siteId}/retry-install | Retry a tracking site's tag install
[**rotate_tracking_site_key**](ConversionsApi.md#rotate_tracking_site_key) | **POST** /v1/tracking-sites/{siteId}/rotate-key | Rotate a tracking site's key
[**send_conversions**](ConversionsApi.md#send_conversions) | **POST** /v1/ads/conversions | Send conversion events to one destination (legacy)
[**send_events**](ConversionsApi.md#send_events) | **POST** /v1/events | Send events to every destination
[**send_tracking_site_install_email**](ConversionsApi.md#send_tracking_site_install_email) | **POST** /v1/tracking-sites/{siteId}/install-email | Email a tracking site's install line
[**test_custom_endpoint**](ConversionsApi.md#test_custom_endpoint) | **POST** /v1/accounts/{accountId}/custom-endpoint/test | Send a test event to a custom endpoint
[**update_ad_conversion_destination**](ConversionsApi.md#update_ad_conversion_destination) | **PATCH** /v1/ads/conversions/destinations/{destinationId} | Update a conversion destination
[**update_ad_conversion_goals**](ConversionsApi.md#update_ad_conversion_goals) | **PATCH** /v1/ads/conversions/goals | Update account conversion goals
[**update_conversion_action**](ConversionsApi.md#update_conversion_action) | **PATCH** /v1/ads/conversions/actions/{actionId} | Update a conversion action's settings
[**update_conversion_destination**](ConversionsApi.md#update_conversion_destination) | **PATCH** /v1/accounts/{accountId}/conversion-destinations/{destinationId} | Update a conversion destination
[**update_custom_conversion_goal**](ConversionsApi.md#update_custom_conversion_goal) | **PATCH** /v1/ads/conversions/custom-goals/{goalId} | Update a custom conversion goal
[**update_forwarding_rule**](ConversionsApi.md#update_forwarding_rule) | **PATCH** /v1/events/forwarding-rules/{ruleId} | Update a forwarding rule
[**update_tracking_site**](ConversionsApi.md#update_tracking_site) | **PATCH** /v1/tracking-sites/{siteId} | Update a tracking site



## add_ad_conversion_associations

> models::AddAdConversionAssociations200Response add_ad_conversion_associations(destination_id, add_ad_conversion_associations_request)
Associate campaigns

Links campaigns to a LinkedIn conversion rule so they track it, reporting which links succeeded or failed.  Returns a per-campaign success/failure result so callers can retry only the rows that failed (e.g. wrong campaign type for the rule's objective). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**destination_id** | **String** |  | [required] |
**add_ad_conversion_associations_request** | [**AddAdConversionAssociationsRequest**](AddAdConversionAssociationsRequest.md) |  | [required] |

### Return type

[**models::AddAdConversionAssociations200Response**](addAdConversionAssociations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## add_conversion_associations

> models::AddAdConversionAssociations200Response add_conversion_associations(account_id, destination_id, add_conversion_associations_request)
Associate campaigns

The first path of `POST /v1/ads/conversions/destinations/{destinationId}/associations` (`addAdConversionAssociations`), which does the same with `accountId` as a parameter. It keeps working. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**destination_id** | **String** |  | [required] |
**add_conversion_associations_request** | [**AddConversionAssociationsRequest**](AddConversionAssociationsRequest.md) |  | [required] |

### Return type

[**models::AddAdConversionAssociations200Response**](addAdConversionAssociations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## adjust_conversions

> models::AdjustConversions200Response adjust_conversions(adjust_conversions_request)
Adjust uploaded conversions

Retracts, restates the value of, or enhances conversions you already sent to Google Ads, Impact or a Microsoft Ads offline conversion goal, for refunds or late customer data. To change Zernio's stored event too, and every platform at once, use `PATCH` or `DELETE /v1/events/{eventId}`.  It adjusts conversions previously uploaded via `POST /v1/ads/conversions`: retract them, restate their value, or enhance them with first-party data.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing.  ### Google Ads, Impact and Microsoft Ads only  Google handles adjustments through the classic Google Ads API (`ConversionAdjustmentUploadService`). The Data Manager `ingestEvents` path used for sending conversions is ingest-only.  On Impact, the partner's commission follows the refund:  - `RETRACTION` reverses the action and `RESTATEMENT` sets its sale amount. Impact has no `ENHANCEMENT`. - The action is found by the `destinationId` event type and `orderId`: the `platformData.order_id` the conversion was sent with, or its `eventId` when it had none. - Impact applies changes asynchronously and refuses them on its side past the action's locking date.  On Microsoft Ads (`ApplyOfflineConversionAdjustments`), only offline conversion goals take changes; a UET tag refuses them:  - `RETRACTION` retracts the conversion and `RESTATEMENT` sets its new value. Microsoft has no `ENHANCEMENT`. - Microsoft has no order id: send `msclkid` and `conversionTime`, the click id and time the conversion was sent with.  Other platforms have no equivalent, so this endpoint returns `405` for them.  ### Adjustment types  - `RETRACTION`: remove the conversion entirely (refund, chargeback, cancelled order, churn). - `RESTATEMENT`: change the conversion's value (upgrade / downgrade / partial refund). Send the corrected **total** value in `restatementValue` (not a delta). - `ENHANCEMENT`: attach first-party identifiers (hashed email / phone) to an existing conversion (enhanced conversions applied after the fact).  ### Identifying the original conversion  Per adjustment, send one of:  - `orderId`: the transaction ID you sent as `eventId` on the original conversion. Recommended, and **required** for `ENHANCEMENT`. - `gclid` + `conversionTime`: the click ID and the original conversion's time (unix seconds). Not available for `ENHANCEMENT`. - `msclkid` + `conversionTime`: the only key on Microsoft Ads.  ### Other fields  - `destinationId` is the same value you send to `POST /v1/ads/conversions`: the conversion action resource name on Google, e.g. `customers/1234567890/conversionActions/987654321`, `<program id>:<event type id>` on Impact, and `accounts/{adAccountId}/conversionGoals/{goalId}` on Microsoft Ads. - PII in `user` is hashed with SHA-256 server-side (Gmail-specific normalization included). Send plaintext. - Times are unix seconds; we convert to Google's required `yyyy-MM-dd HH:mm:ss+00:00` format.  ### Limits  Up to 2000 adjustments per request. Partial failure is supported (inspect `adjustmentsFailed` / `failures[]`). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**adjust_conversions_request** | [**AdjustConversionsRequest**](AdjustConversionsRequest.md) |  | [required] |

### Return type

[**models::AdjustConversions200Response**](adjustConversions_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## check_tracking_site_hostname

> models::CreateTrackingSite201Response check_tracking_site_hostname(site_id)
Check a tracking site's custom subdomain now

Runs the hourly check of the site's `customHostname` at once, so a DNS record just added shows without the wait. When the hostname is pending and its record is now in place, it becomes `active`. Otherwise the site is returned as it is.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |

### Return type

[**models::CreateTrackingSite201Response**](createTrackingSite_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## check_tracking_site_proxy

> models::CreateTrackingSite201Response check_tracking_site_proxy(site_id)
Check a tracking site's own-domain path

Loads `https://<first domain><proxyPath>/z.js` from Zernio's servers and records whether your proxy serves the tag, signed, in `proxy.status`. Once `verified`, cookies come from your own domain and Safari keeps them; a connected Tag Manager container moves to the path. Also runs after `proxyPath` changes.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |

### Return type

[**models::CreateTrackingSite201Response**](createTrackingSite_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## check_tracking_site_tag

> models::CheckTrackingSiteTag200Response check_tracking_site_tag(site_id)
Check the tag on a tracking site's homepage

Loads `https://<first domain>/` from Zernio's servers and says whether the site's tag is on it, before any visit arrives.  The load stops after 8 seconds and reads the first 2 MB. Redirects are followed only within the site's domains. A site is loaded at most once every 10 seconds: a call within that window gets the last answer. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |

### Return type

[**models::CheckTrackingSiteTag200Response**](checkTrackingSiteTag_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_ad_conversion_destination

> models::CreateAdConversionDestination201Response create_ad_conversion_destination(create_ad_conversion_destination_request)
Create a conversion destination

Creates a new place to send conversion events: a Google Ads conversion action or a LinkedIn conversion rule.  Supported for LinkedIn (conversion rule) and Google Ads (conversion action). It returns 405 for:  - Meta and OpenAI Ads: their pixels are created via their own tracking-tags flow instead (`POST /v1/accounts/{accountId}/tracking-tags`) - Reddit: create Reddit pixels in Reddit Ads Manager  ### LinkedIn  Creation is NOT idempotent. A retry creates a second destination. Deduplicate before retrying.  The rule is created with `conversionMethod=CONVERSIONS_API` and (by default) auto-associated with all of the ad account's campaigns via `autoAssociationType=ALL_CAMPAIGNS`. Pass `autoAssociationType: NONE` to opt out and manage associations explicitly via the associations endpoints below.  365-day attribution windows are only valid for these rule types; the API rejects other combinations locally:  - `SUBMIT_APPLICATION` - `PURCHASE` - `ADD_TO_CART` - `QUALIFIED_LEAD` - `LEAD`  ### Google Ads  Calling with a name that already exists reuses the existing conversion action transparently (the response is identical to a fresh create).  Calling with the same name but a different category, or a name already used by a website (`WEBPAGE`) action, returns a typed `IDEMPOTENCY_CONFLICT` (409) rather than silently returning the mismatched action.  The conversion action is created with `type=UPLOAD_CLICKS` (required for API-uploaded offline conversions, immutable after creation).  The `type` field carries the Google `ConversionActionCategory` enum value, e.g. `PURCHASE`, `SUBSCRIBE_PAID`, `SIGNUP`, `IMPORTED_LEAD`, `BOOK_APPOINTMENT`. Unified standard event names (e.g. `Purchase`, `Subscribe`, `CompleteRegistration`, `Lead`, `Schedule`) are resolved to their Google category equivalents automatically.  The action defaults to secondary (non-primary) to avoid immediately steering Smart Bidding; pass `primaryForGoal: true` to opt in. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_ad_conversion_destination_request** | [**CreateAdConversionDestinationRequest**](CreateAdConversionDestinationRequest.md) |  | [required] |

### Return type

[**models::CreateAdConversionDestination201Response**](createAdConversionDestination_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_ad_custom_conversion

> models::CustomConversionResult create_ad_custom_conversion(create_ad_custom_conversion_request)
Create custom conversion

Creates a Meta custom conversion for ads to optimise toward, reusing an existing one with the same name and pixel.  It provisions the Meta custom conversion an ads flow optimises toward, and hands back the `customConversionId` for `promotedObject.customConversionId` on POST /v1/ads/create. This removes the manual \"create it in Ads Manager first\" step.  ### Reuse is ours, not Meta's  Meta's create is not idempotent, so a retried request would otherwise mint a duplicate carrying none of the original's optimisation history.  A non-archived conversion with the same `name` on the same `pixelId` is returned instead of created, with `reused: true` and a 200 rather than a 201.  ### Rule  `rule` is forwarded verbatim in Meta's own grammar (e.g. `{\"url\": {\"i_contains\": \"thank-you\"}}`). Meta validates it and rejects a malformed one with \"A conversion rule is required at creation time\". 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_ad_custom_conversion_request** | [**CreateAdCustomConversionRequest**](CreateAdCustomConversionRequest.md) |  | [required] |

### Return type

[**models::CustomConversionResult**](CustomConversionResult.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_conversion_action

> models::CreateConversionAction201Response create_conversion_action(create_conversion_action_request)
Create conversion action

Creates a Google Ads conversion action: a website one counted by a tag on your site, or one counted from the conversions you send to Zernio.  - `type: WEBPAGE` creates a website action and returns it with the tag snippets to install, read back after creation since Google never returns them on the create response itself. - `type: UPLOAD_CLICKS` creates an action for the conversions sent with `POST /v1/events`, the same action `POST /v1/ads/conversions/destinations` creates. It is secondary unless `primaryForGoal: true`.  The category defaults to `DEFAULT`. A name already used by another action returns Google's error.  Clears the cached list that `GET` on this resource would otherwise keep serving. Google-only; other platforms return `501`.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_conversion_action_request** | [**CreateConversionActionRequest**](CreateConversionActionRequest.md) |  | [required] |

### Return type

[**models::CreateConversionAction201Response**](createConversionAction_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_conversion_destination

> models::CreateAdConversionDestination201Response create_conversion_destination(account_id, create_conversion_destination_request)
Create a conversion destination

The first path of `POST /v1/ads/conversions/destinations` (`createAdConversionDestination`), which does the same with `accountId` as a parameter. It keeps working. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | SocialAccount ID (linkedinads or googleads). | [required] |
**create_conversion_destination_request** | [**CreateConversionDestinationRequest**](CreateConversionDestinationRequest.md) |  | [required] |

### Return type

[**models::CreateAdConversionDestination201Response**](createAdConversionDestination_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_custom_conversion_goal

> models::CreateSharedBudget201ResponseBudget create_custom_conversion_goal(create_custom_conversion_goal_request)
Create a custom conversion goal

Creates a Google Ads custom conversion goal from a set of conversion actions, so a campaign can bid on just those.  Creates a custom conversion goal from conversion action ids. Point a campaign at it with `PATCH /v1/ads/campaigns/{campaignId}/conversion-goals`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_custom_conversion_goal_request** | [**CreateCustomConversionGoalRequest**](CreateCustomConversionGoalRequest.md) |  | [required] |

### Return type

[**models::CreateSharedBudget201ResponseBudget**](createSharedBudget_201_response_budget.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_event_destination

> models::CreateEventDestination201Response create_event_destination(create_event_destination_request)
Add an event destination

The first name of `POST /v1/events/forwarding-rules`, which saves the same rule. It keeps working and answers under `destination`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_event_destination_request** | [**CreateEventDestinationRequest**](CreateEventDestinationRequest.md) |  | [required] |

### Return type

[**models::CreateEventDestination201Response**](createEventDestination_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_facebook_dataset

> models::CreateFacebookDataset200Response create_facebook_dataset(create_facebook_dataset_request)
Get the Page dataset for Messenger events

Returns the dataset of a connected Facebook Page (Meta creates it the first time, a Page has one). Messenger conversion events count only on this dataset: send them with `POST /v1/ads/conversions` using the Facebook Page `accountId`, this `datasetId` as `destinationId`, `actionSource` `business_messaging` and `messaging.channel` `messenger`.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing.  The Page must be connected, or reconnected, so it grants the `page_events` permission. Without it the endpoint returns 422 asking the user to reconnect the Page. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_facebook_dataset_request** | [**CreateFacebookDatasetRequest**](CreateFacebookDatasetRequest.md) |  | [required] |

### Return type

[**models::CreateFacebookDataset200Response**](createFacebookDataset_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_forwarding_rule

> models::CreateForwardingRule201Response create_forwarding_rule(create_forwarding_rule_request)
Add a forwarding rule

Saves where a profile's events go: every event sent to `POST /v1/events` for that profile is then forwarded to this destination.  Pick `destinationId` from `GET /v1/ads/conversions/destinations`. Set `eventNames` to forward only those events, such as only `Purchase`; leave it out to forward every event.  - `eventNameMap` renames events for this destination (send your `Lead` as its `Purchase`). - `valueOverride` changes the value it gets (a fixed amount or a percent of the event's value). - `valueCondition` forwards only events above, below or equal to a value. - `eventValues` sets the value of each event name (a `Lead` worth 20 EUR, a `QualifiedLead` worth 150 EUR) and wins over `valueOverride` for the names it lists. - `agentPolicy` decides what happens to conversions an AI agent made itself: sent as usual, renamed, sent alone, or left out.  Each applies to this rule only: the event is stored, and sent to other rules, as received. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_forwarding_rule_request** | [**CreateForwardingRuleRequest**](CreateForwardingRuleRequest.md) |  | [required] |

### Return type

[**models::CreateForwardingRule201Response**](createForwardingRule_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_tracking_site

> models::CreateTrackingSite201Response create_tracking_site(idempotency_key, create_tracking_site_request)
Turn on server-side tracking for a website

Creates a tracking site. With `storeAccountId`, Zernio installs its tag on the connected Shopify, WordPress, Wix or Webflow site. A WordPress site needs no WooCommerce.  With only `url`, paste the returned `install.snippet` into the site. Adding a `url` the profile already tracks returns that site and its snippet instead of creating a second one.  Without `adAccounts`, the ad accounts you picked for each connection get a forwarding rule, so website conversions reach them at once. With `adAccounts`, the site sends its conversions to those ad accounts only:  - Each one is checked before the site is created, so a refused one creates nothing. - The site's `destinationsMode` is `manual`, so no other ad account is linked to it. - A destination the profile already sends to keeps its rule and filters, and the new site joins it. - Adding a `url` the profile already tracks links the ad accounts to that site.  `checks` shows each step; `setup.status` turns `ready` when all have passed. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**idempotency_key** | **String** | A unique key per site you create, such as a UUID. A retry with the same key and body returns the same site. | [required] |
**create_tracking_site_request** | [**CreateTrackingSiteRequest**](CreateTrackingSiteRequest.md) |  | [required] |

### Return type

[**models::CreateTrackingSite201Response**](createTrackingSite_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_ad_conversion_destination

> delete_ad_conversion_destination(account_id, destination_id, ad_account_id)
Delete a conversion destination

Disables a LinkedIn conversion rule, which is how LinkedIn deletes it; the rule can still be read afterwards.  LinkedIn-only today. LinkedIn does not expose hard-delete on conversion rules; what their UI calls \"delete\" is the same `enabled: false` flip we apply here. The rule remains fetchable via GET with `status: 'inactive'`; the unified discovery endpoint hides it by default.  `adAccountId` may be passed as a query parameter (recommended) or as a JSON body field for clients that can send DELETE bodies. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The connected ads account (SocialAccount ID). | [required] |
**destination_id** | **String** |  | [required] |
**ad_account_id** | Option<**String**> | Required as query OR in JSON body. |  |

### Return type

 (empty response body)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_conversion_destination

> delete_conversion_destination(account_id, destination_id, ad_account_id)
Delete a conversion destination

The first path of `DELETE /v1/ads/conversions/destinations/{destinationId}` (`deleteAdConversionDestination`), which does the same with `accountId` as a parameter. It keeps working. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**destination_id** | **String** |  | [required] |
**ad_account_id** | Option<**String**> | Required as query OR in JSON body. |  |

### Return type

 (empty response body)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_event_destination

> models::DeleteSmsSenderId200Response delete_event_destination(destination_id)
Remove an event destination

The first name of `DELETE /v1/events/forwarding-rules/{ruleId}`. `destinationId` here is the rule `id`, not the platform destination.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**destination_id** | **String** |  | [required] |

### Return type

[**models::DeleteSmsSenderId200Response**](deleteSmsSenderId_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_forwarding_rule

> models::DeleteSmsSenderId200Response delete_forwarding_rule(rule_id)
Remove a forwarding rule

Stops forwarding events to this rule's destination. Events already sent are not affected.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**rule_id** | **String** | The rule `id`. | [required] |

### Return type

[**models::DeleteSmsSenderId200Response**](deleteSmsSenderId_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_tracking_site

> delete_tracking_site(site_id)
Delete a tracking site

Stops collecting at once, removes the tag from the connected store and releases the custom subdomain. Events already stored are kept.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |

### Return type

 (empty response body)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_conversion_destination

> models::GetAdConversionDestination200Response get_ad_conversion_destination(account_id, destination_id, ad_account_id)
Get a conversion destination

Shows one LinkedIn conversion rule with its full settings.  LinkedIn-only today. Returns the full destination record for one conversion rule. The `adAccountId` query parameter is required because LinkedIn rules are scoped to a sponsored ad account. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The connected ads account (SocialAccount ID). | [required] |
**destination_id** | **String** |  | [required] |
**ad_account_id** | **String** | Numeric ID or full `urn:li:sponsoredAccount:{id}` URN. | [required] |

### Return type

[**models::GetAdConversionDestination200Response**](getAdConversionDestination_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_conversion_metrics

> models::GetAdConversionMetrics200Response get_ad_conversion_metrics(account_id, destination_id, ad_account_id, start_date, end_date, granularity)
Get attribution metrics

Shows the conversions an ad network credited to a destination over time, bucketed by date.  **LinkedIn** (a conversion rule): `externalWebsiteConversions`, `externalWebsitePostClickConversions`, `externalWebsitePostViewConversions`, `conversionValueInLocalCurrency`, `qualifiedLeads`, `costInLocalCurrency`.  **Google Ads** (a conversion action, `destinationId` as `customers/{customerId}/conversionActions/{id}` or the bare id; `adAccountId` is the customer id): `conversions`, `conversionsValue`, `allConversions`, `allConversionsValue`. Dates are in the Google Ads account's time zone, days with no conversions have no row, and month and year buckets are cut to the asked range.  Other platforms answer 405.  Date-range constraints on LinkedIn: - `granularity=DAILY` is retained for ~6 months only - `granularity=ALL` with a range > 6 months auto-rounds to month boundaries - `granularity=MONTHLY`/`YEARLY` retains 24 months  Throttle: LinkedIn caps adAnalytics at 45M metric values per 5-minute window across the calling token. Single-rule queries are well within that limit; surfaces as 429 if hit. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The connected ads account (SocialAccount ID). | [required] |
**destination_id** | **String** |  | [required] |
**ad_account_id** | **String** |  | [required] |
**start_date** | **String** |  | [required] |
**end_date** | Option<**String**> |  |  |
**granularity** | Option<**String**> |  |  |[default to DAILY]

### Return type

[**models::GetAdConversionMetrics200Response**](getAdConversionMetrics_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_conversion_destination

> models::GetAdConversionDestination200Response get_conversion_destination(account_id, destination_id, ad_account_id)
Get a conversion destination

The first path of `GET /v1/ads/conversions/destinations/{destinationId}` (`getAdConversionDestination`), which does the same with `accountId` as a parameter. It keeps working. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**destination_id** | **String** |  | [required] |
**ad_account_id** | **String** | Numeric ID or full `urn:li:sponsoredAccount:{id}` URN. | [required] |

### Return type

[**models::GetAdConversionDestination200Response**](getAdConversionDestination_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_conversion_metrics

> models::GetAdConversionMetrics200Response get_conversion_metrics(account_id, destination_id, ad_account_id, start_date, end_date, granularity)
Get attribution metrics

The first path of `GET /v1/ads/conversions/destinations/{destinationId}/metrics` (`getAdConversionMetrics`), which does the same with `accountId` as a parameter. It keeps working. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**destination_id** | **String** |  | [required] |
**ad_account_id** | **String** |  | [required] |
**start_date** | **String** |  | [required] |
**end_date** | Option<**String**> |  |  |
**granularity** | Option<**String**> |  |  |[default to DAILY]

### Return type

[**models::GetAdConversionMetrics200Response**](getAdConversionMetrics_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_conversion_paths

> models::GetConversionPaths200Response get_conversion_paths(from_date, to_date, profile_id, limit)
List the touch paths that lead to conversions

The most frequent sequences of touches people made before a conversion (sale, lead or another counted event) whose time falls in the range: ad clicks, tagged visits, search, referrals and earlier lead forms, oldest first.  Only conversions with more than one touch have a path. Without `profileId` it covers every profile you can access.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**from_date** | **String** |  | [required] |
**to_date** | **String** | Inclusive. At most 400 days after `fromDate`. | [required] |
**profile_id** | Option<**String**> | The profile to read. Omit for every profile you can access. |  |
**limit** | Option<**i32**> |  |  |[default to 10]

### Return type

[**models::GetConversionPaths200Response**](getConversionPaths_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_conversions_quality

> models::GetConversionsQuality200Response get_conversions_quality(account_id, destination_id)
Get Event Match Quality

Shows how well your server-side conversion events match users, with event match quality and coverage for Meta or Pinterest.  Reads Meta Event Match Quality (EMQ) and pixel↔CAPI event coverage for a pixel/dataset, live from Meta's Dataset Quality API. Web events only (a Meta limitation). Other platforms return 405, except Pinterest.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing.  Pinterest (`pinterestads`): `destinationId` is the numeric ad account id. Rows come from Pinterest's Event Quality Score for Conversions API web events over the last 14 days, one per event name, with each identifier's coverage in `matchKeys` and `eventCoveragePercentage` set to the tag/API `event_id` overlap. No `compositeScore`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | SocialAccount _id (a metaads or pinterestads account). | [required] |
**destination_id** | **String** | Meta pixel/dataset ID, or the numeric Pinterest ad account id. | [required] |

### Return type

[**models::GetConversionsQuality200Response**](getConversionsQuality_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_event

> models::GetEvent200Response get_event(event_id, profile_id)
Get one stored event and its deliveries

Returns one stored event of a profile (the latest copy of it) and, for each destination it was forwarded to, the newest send: `sent`, `retrying` (failed for now and queued again), `failed` (final) or `dropped` (left out on purpose, `errorCode` says why).  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**event_id** | **String** | The `eventId` the event was sent with. | [required] |
**profile_id** | **String** | Profile the event belongs to. | [required] |

### Return type

[**models::GetEvent200Response**](getEvent_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_events_accuracy

> models::GetEventsAccuracy200Response get_events_accuracy(profile_id, period)
Get delivery accuracy per destination

For each forwarding rule of a profile: what its destination received over a period, and how many of the profile's real sales reached it.  `deliveries` counts every event sent to the destination in the period, whatever its source, by the latest outcome of each. `accuracy` compares only sales: Shopify and WooCommerce orders and Stripe payments, as Elevar's Channel Accuracy does. Sales a rule leaves out by choice do not count against it.  Without `profileId` it covers every profile you can access.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | Option<**String**> | The profile to read. Omit to cover every profile you can access. |  |
**period** | Option<**String**> | The window, ending now: `today` (since 00:00 UTC), or the last 7, 30 or 90 days. |  |[default to 7d]

### Return type

[**models::GetEventsAccuracy200Response**](getEventsAccuracy_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_events_overview

> models::GetEventsOverview200Response get_events_overview(profile_id)
Get today's tracking overview

How a profile's conversion tracking is doing today (UTC day): events stored, how many reached the ad platforms, each forwarding rule's destination, each event source and, when the profile has a tracking site, the site's funnel.  Without `profileId` it covers every profile you can access, summed across them.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | Option<**String**> | The profile to read. Omit to cover every profile you can access, summed across them. |  |

### Return type

[**models::GetEventsOverview200Response**](getEventsOverview_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_events_overview_daily

> models::GetEventsOverviewDaily200Response get_events_overview_daily(profile_id, period, event_name, sources, platform)
Get daily tracking figures

The tracking figures of a period, day by day (UTC): events stored per event name, events sent to each ad platform and how many it accepted, the period's totals in the same shape as the overview's `today`, and how many website conversions each platform's browser pixel missed.  An event sent to a destination counts once, on the day of its first send, by its latest outcome. Without `profileId` it covers every profile you can access. `eventName`, `sources` and `platform` narrow every figure.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | Option<**String**> | The profile to read. Omit to cover every profile you can access, summed across them. |  |
**period** | Option<**String**> | The days to cover, each ending today (UTC): `today`, the last 7, 30 or 90 days. |  |[default to 7d]
**event_name** | Option<**String**> | Only events of this name, such as `Purchase`. |  |
**sources** | Option<**String**> | Comma-separated sources (`web`, `shopify`, `stripe`, `api`...). Only events from them. |  |
**platform** | Option<**String**> | Only sends to this platform (`metaads`, `googleads`...), and only the events sent to it. |  |

### Return type

[**models::GetEventsOverviewDaily200Response**](getEventsOverviewDaily_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ltv_cohorts

> models::GetLtvCohorts200Response get_ltv_cohorts(from_month, to_month, profile_id)
Get buyer cohorts by first purchase month and first channel

Buyers grouped by the month of their first purchase and the platform that first brought them, with their purchases added up over the year after (months 0, 1, 3, 6 and 12).  A buyer is a hashed email, else external id, else phone. The first channel is the first touch's platform, else the first purchase's own campaign, else `none`. Values stay in each purchase's currency, one row per currency.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**from_month** | **String** |  | [required] |
**to_month** | **String** |  | [required] |
**profile_id** | Option<**String**> | The profile to read. Omit for every profile you can access. |  |

### Return type

[**models::GetLtvCohorts200Response**](getLtvCohorts_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_survey_answers

> models::GetSurveyAnswers200Response get_survey_answers(from_date, to_date, profile_id, limit)
Get post-purchase survey answers

How buyers said they heard about the store, from the \"How did you hear about us?\" block on the Shopify thank-you page. Each answer comes with its orders and their revenue.  Every answer comes back by default. With `limit`, the most given answers up to `limit` come one by one in `answers` and any past them are added up in `other`.  Revenue is what the orders are worth now (refunds taken off), summed across currencies as sent. Without `profileId` it covers every profile you can access.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**from_date** | **String** | First day an answer was given. | [required] |
**to_date** | **String** | Inclusive. At most 400 days after `fromDate`. | [required] |
**profile_id** | Option<**String**> | The profile to read. Omit for every profile you can access. |  |
**limit** | Option<**i32**> | Name at most this many answers, most given first, and add up the rest in `other`. Omit for every answer. |  |

### Return type

[**models::GetSurveyAnswers200Response**](getSurveyAnswers_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_tracking_site

> models::CreateTrackingSite201Response get_tracking_site(site_id)
Get a tracking site

One site, with its snippet, its custom subdomain and the latest result of each setup check.  To wait for the tag, subscribe to the `tracking_site.ready` webhook. If you poll, read the site at most every 10 seconds and stop once `setup.status` is `ready` or `failed`: a pasted tag stays `pending` until the first visit.  A 429 carries `Retry-After` and `details.retryAfterSeconds`: wait that long before the next read. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |

### Return type

[**models::CreateTrackingSite201Response**](createTrackingSite_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_tracking_site_dns_setup

> models::GetTrackingSiteDnsSetup200Response get_tracking_site_dns_setup(site_id)
Get a one-click DNS setup link for a tracking site

Where the site's owner approves the `customHostname` DNS record at their DNS provider in one click (Domain Connect), instead of adding it by hand.  `supported` is false when the site has no `customHostname`, the hostname is already `active`, or the DNS provider does not offer Domain Connect for Zernio's record. Then add the record shown on the site by hand. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |

### Return type

[**models::GetTrackingSiteDnsSetup200Response**](getTrackingSiteDnsSetup_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## install_tracking_site_with_tag_manager

> models::CreateTrackingSite201Response install_tracking_site_with_tag_manager(site_id, install_tracking_site_with_tag_manager_request)
Install a tracking site's tag through Google Tag Manager

Moves a site whose line is pasted by hand onto a Google Tag Manager container, which then publishes the site's tag. The site keeps its `siteKey`, its forwarding rules and its settings.  `storeAccountId` is a Google Tag Manager connection on the site's profile. List the containers it can edit with `GET /v1/tracking-sites/tag-manager-containers`. The install runs in the background: read the site's `checks` for its result, and call `POST /v1/tracking-sites/{siteId}/retry-install` if it failed. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |
**install_tracking_site_with_tag_manager_request** | [**InstallTrackingSiteWithTagManagerRequest**](InstallTrackingSiteWithTagManagerRequest.md) |  | [required] |

### Return type

[**models::CreateTrackingSite201Response**](createTrackingSite_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## link_tracking_site_ad_account

> models::LinkTrackingSiteAdAccount201Response link_tracking_site_ad_account(link_tracking_site_ad_account_request)
Send a profile's conversions to an ad account

Creates a forwarding rule that sends the profile's conversions to one ad account: to `destinationId` when given, else its purchase destination, else a purchase destination Zernio creates for it (always created with `newDestination: true`).  Linking a destination already linked returns its rule with its filters set to the ones given. With `replaceRuleId` the new rule is written before that one is removed, so an account moving to another destination never stops receiving.  A new Meta rule that forwards the website also forwards its `PageView`s unless `webEventNames` says otherwise. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**link_tracking_site_ad_account_request** | [**LinkTrackingSiteAdAccountRequest**](LinkTrackingSiteAdAccountRequest.md) |  | [required] |

### Return type

[**models::LinkTrackingSiteAdAccount201Response**](linkTrackingSiteAdAccount_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_conversion_associations

> models::ListAdConversionAssociations200Response list_ad_conversion_associations(account_id, destination_id, ad_account_id)
List associated campaigns

Lists the LinkedIn campaigns that track a conversion rule, so you can spot newer campaigns that still need linking.  LinkedIn-only today. Returns the campaigns currently associated with this conversion rule. Auto-association on rule creation runs once at create time; campaigns created after the rule still need explicit association. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The connected ads account (SocialAccount ID). | [required] |
**destination_id** | **String** |  | [required] |
**ad_account_id** | **String** |  | [required] |

### Return type

[**models::ListAdConversionAssociations200Response**](listAdConversionAssociations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_conversion_destinations

> models::ListAdConversionDestinations200Response list_ad_conversion_destinations(account_id)
List conversion destinations

Lists where an ad account can receive conversion events (pixels, conversion actions or rules), so you know where to send them.  Returns the list of pixels (Meta), conversion actions (Google), conversion rules (LinkedIn), pixels (OpenAI Ads, Reddit) or ad accounts (Pinterest) accessible to the connected ads account. Save the returned `id` as a destination with `POST /v1/events/forwarding-rules` (or pass it in `destinations` on `POST /v1/events`).  For Google and LinkedIn, each destination's `type` reflects the conversion type (PURCHASE, LEAD, SIGN_UP, etc.), and the event type is locked to the destination. For Meta, OpenAI Ads and Reddit, `type` is absent: pixels accept any event name per request.  For Reddit, the pixels of every ad account the connection reaches (only the scoped ones when the connection has an ad-account scope), each with the `adAccountId` that owns it. Reddit pixels are created in Reddit Ads Manager, not through Zernio.  For LinkedIn, destinations are returned across every sponsored ad account the connected token can access; the `adAccountId` field on each destination identifies the parent ad account and is required for subsequent CRUD calls (update, delete, associations, metrics).  For Campaign Manager 360, the Floodlight activities of every advertiser the connected profile reaches, each listed once with one advertiser of its Floodlight configuration as `adAccountId`. Each advertiser's `floodlightConfigurationId`, also for an advertiser with no activities Zernio can read, is in `GET /v2/tracking/destinations` with the connection as `accountId`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | SocialAccount ID (metaads, googleads, linkedinads, tiktokads, openaiads, pinterestads, or redditads). | [required] |

### Return type

[**models::ListAdConversionDestinations200Response**](listAdConversionDestinations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_conversion_goals

> models::ListAdConversionGoals200Response list_ad_conversion_goals(account_id, ad_account_id, customer_id)
List account conversion goals

Lists a Google Ads account's default conversion goals, which ones are used for bidding, and the conversion actions in each.  These are Google Ads account-default conversion goals (CustomerConversionGoal), one per category and origin. Each goal carries:  - `biddable`: whether the goal is used for bidding and reported in the Conversions column. - The conversion actions that belong to it, each flagged `primaryForGoal` (primary) or not (secondary).  ### Caching  Reads are cached for 10 minutes. When the shared Google quota is exhausted, the last successful result is served with `stale: true`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (Google Ads) | [required] |
**ad_account_id** | Option<**String**> | Google customer id. Required when the connection has multiple customers. |  |
**customer_id** | Option<**String**> | Alias of adAccountId |  |

### Return type

[**models::ListAdConversionGoals200Response**](listAdConversionGoals_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_custom_conversions

> models::ListAdCustomConversions200Response list_ad_custom_conversions(account_id, ad_account_id)
List custom conversions

Lists a Meta ad account's custom conversions, including archived ones.  The ad account's Meta custom conversions, including archived ones (`isArchived`). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Meta ads SocialAccount id. | [required] |
**ad_account_id** | **String** | Meta ad account id (act_<n>). | [required] |

### Return type

[**models::ListAdCustomConversions200Response**](listAdCustomConversions_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_conversion_actions

> models::ListConversionActions200Response list_conversion_actions(account_id, ad_account_id, customer_id, r#type)
List conversion actions

Lists the conversion actions in a Google Ads account, with the website tag snippets to install where available.  Lists Google Ads conversion actions on the resolved customer, all types by default. Each action's `tagSnippets` (global site tag + event snippet) is included when Google has them for that action's type, e.g. `WEBPAGE`. Google-only; other platforms return `501`.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing.  `adAccountId` (alias `customerId`) is optional: when omitted, it is resolved from the connection's accessible Google Ads customers, and the call fails with `400` when more than one is accessible (pass `adAccountId` to disambiguate).  The list itself is cached for the quota window (1 hour fresh, up to 7 days last-good; the cache key does not vary on `type`). The response carries `cachedAt` and `stale`, set when a quota-exhausted call falls back to the last-good copy instead of a live read. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | SocialAccount _id (must be a googleads account). | [required] |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Resolved automatically when the connection has exactly one accessible customer. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |
**r#type** | Option<**String**> | Filter by Google's ConversionActionType enum (e.g. WEBPAGE, UPLOAD_CLICKS). |  |

### Return type

[**models::ListConversionActions200Response**](listConversionActions_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_conversion_associations

> models::ListAdConversionAssociations200Response list_conversion_associations(account_id, destination_id, ad_account_id)
List associated campaigns

The first path of `GET /v1/ads/conversions/destinations/{destinationId}/associations` (`listAdConversionAssociations`), which does the same with `accountId` as a parameter. It keeps working. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**destination_id** | **String** |  | [required] |
**ad_account_id** | **String** |  | [required] |

### Return type

[**models::ListAdConversionAssociations200Response**](listAdConversionAssociations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_conversion_destinations

> models::ListConversionDestinations200Response list_conversion_destinations(account_id)
List conversion destinations

The first path of `GET /v1/ads/conversions/destinations` (`listAdConversionDestinations`), which does the same with `accountId` as a parameter. It keeps working. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | SocialAccount ID (metaads, googleads, linkedinads, tiktokads, openaiads, pinterestads, or redditads). | [required] |

### Return type

[**models::ListConversionDestinations200Response**](listConversionDestinations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_custom_conversion_goals

> models::ListCustomConversionGoals200Response list_custom_conversion_goals(account_id, ad_account_id, customer_id)
List custom conversion goals

Lists the custom conversion goals in a Google Ads account, each a named set of conversion actions a campaign can bid on.  Google Ads custom conversion goals (a named set of conversion actions a campaign can bid on). Removed goals are excluded. Cached like the other Google reads. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (Google Ads) | [required] |
**ad_account_id** | Option<**String**> | Google customer id. Required when the connection has multiple customers. |  |
**customer_id** | Option<**String**> | Alias of adAccountId |  |

### Return type

[**models::ListCustomConversionGoals200Response**](listCustomConversionGoals_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_event_destinations

> models::ListEventDestinations200Response list_event_destinations(profile_id)
List event destinations

The first name of `GET /v1/events/forwarding-rules`, which lists the same rules. It keeps working and answers under `destinations`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | Option<**String**> |  |  |

### Return type

[**models::ListEventDestinations200Response**](listEventDestinations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_event_names

> models::ListEventNames200Response list_event_names(profile_id)
List stored event names

The event names stored for a profile in the last 30 days, with how many events carry each, most used first. It includes custom names, such as a site's own events, so you can filter `GET /v1/events` by `eventName`.  Without `profileId` it covers every profile you can access. Retracted events are left out.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | Option<**String**> | The profile to read. Omit to cover every profile you can access. |  |

### Return type

[**models::ListEventNames200Response**](listEventNames_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_events

> models::ListEvents200Response list_events(profile_id, limit, from, to, event_name, source, platform, delivery_status, from_ad, campaign_id, cursor)
List stored events

Lists the conversion events stored by `POST /v1/events`, newest first: for one profile, or for every profile you can access when `profileId` is omitted.  Personal data is never returned: `hasEmail`, `hasPhone` and `hasExternalId` only say whether the event carried that identifier. Events sent with `testCode` are not stored, so they never appear here.  Paginate with `cursor`: pass the `nextCursor` of the previous page until it comes back `null`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | Option<**String**> | The profile to list. Omit to cover every profile you can access. |  |
**limit** | Option<**i32**> |  |  |[default to 50]
**from** | Option<**String**> | Only events at or after this time (ISO 8601, on the event time). |  |
**to** | Option<**String**> | Only events before this time (ISO 8601, on the event time). |  |
**event_name** | Option<**String**> | Only events with this name, such as `Purchase`. |  |
**source** | Option<**String**> | Only events from this source, such as `stripe` for the payments of a connected Stripe account. |  |
**platform** | Option<**String**> | Only events sent to this ad platform, such as `metaads` or `googleads`. |  |
**delivery_status** | Option<**String**> | Only events whose latest send to a destination (of `platform`, when given) was accepted (`sent`) or was not (`failed`: failed or still retrying). |  |
**from_ad** | Option<**bool**> | `true`: only events carrying an ad click or a campaign (a gclid, gbraid or wbraid, a `zrn`, or a matched campaign). `false`: only the others. |  |
**campaign_id** | Option<**String**> | Only events of this ad platform campaign id: matched to it, or behind a Google click of it. |  |
**cursor** | Option<**String**> | `nextCursor` from the previous page. |  |

### Return type

[**models::ListEvents200Response**](listEvents_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_forwarding_rules

> models::ListForwardingRules200Response list_forwarding_rules(profile_id)
List forwarding rules

Lists the forwarding rules of one profile, or of every profile you can access. A rule sends a profile's events to one ad platform destination.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | Option<**String**> |  |  |

### Return type

[**models::ListForwardingRules200Response**](listForwardingRules_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_tag_manager_containers

> models::ListTagManagerContainers200Response list_tag_manager_containers(profile_id, account_id)
List Google Tag Manager containers

The web containers a Google Tag Manager connection on the profile can edit, to choose where a site's tag goes (`tagManagerContainer` on `POST /v1/tracking-sites` or `POST /v1/tracking-sites/{siteId}/tag-manager`).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** |  | [required] |
**account_id** | **String** | A Google Tag Manager account connected to the profile. | [required] |

### Return type

[**models::ListTagManagerContainers200Response**](listTagManagerContainers_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_tracking_site_ad_accounts

> models::ListTrackingSiteAdAccounts200Response list_tracking_site_ad_accounts(profile_id)
List a profile's ad accounts that can receive conversions

Every ad account on the profile's connected ad platforms that can receive conversions, with the destinations (pixels, conversion actions, event sets) it can send to and the forwarding rules that already link it.  Link one with `POST /v1/tracking-sites/ad-accounts/link`. An account whose destinations could not be read carries `error`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | **String** |  | [required] |

### Return type

[**models::ListTrackingSiteAdAccounts200Response**](listTrackingSiteAdAccounts_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_tracking_site_ad_clicks

> models::ListTrackingSiteAdClicks200Response list_tracking_site_ad_clicks(site_id)
List a tracking site's ad clicks by platform

Landings on the site from ad clicks in the last 7 days, by the platform the click id names (an ad platform such as `google` or `meta`, or an affiliate network such as `impact`), most first.  A landing whose URL carries click ids of two platforms counts for both. The call scans the week's page views: read it when you show a site, not in a poll. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |

### Return type

[**models::ListTrackingSiteAdClicks200Response**](listTrackingSiteAdClicks_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_tracking_site_recent_hits

> models::ListTrackingSiteRecentHits200Response list_tracking_site_recent_hits(site_id)
List a tracking site's latest hits

The latest 50 hits the site sent in the last 30 minutes, newest first: a live view to confirm the tag works and which events and pixels fire.  It never returns the visitor, the URL's query, the IP address or the user agent. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |

### Return type

[**models::ListTrackingSiteRecentHits200Response**](listTrackingSiteRecentHits_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_tracking_site_seen_events

> models::ListTrackingSiteSeenEvents200Response list_tracking_site_seen_events(site_id)
List unmapped events seen on a tracking site

Event names the site sent in the last 7 days that are not mapped to a conversion, such as dataLayer events a Tag Manager setup pushes: up to 100, most hits first, bots left out. Names already in the site's `customEvents` are left out.  Add one to `customEvents` with `PATCH /v1/tracking-sites/{siteId}` to record it, and with `conversion: true` to forward it. Only hits after that change count. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |

### Return type

[**models::ListTrackingSiteSeenEvents200Response**](listTrackingSiteSeenEvents_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_tracking_sites

> models::ListTrackingSites200Response list_tracking_sites(profile_id, tracking_status, limit, cursor)
List tracking sites

The websites whose visits and conversions Zernio collects, newest first. Pass `profileId` to list one profile's sites.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**profile_id** | Option<**String**> |  |  |
**tracking_status** | Option<**String**> | Only the sites with this `trackingStatus`, for example `no_ad_account_linked` or `choose_ad_account` to find the sites that need action. A site Zernio has not evaluated yet matches none but `tag_not_installed`. |  |
**limit** | Option<**i32**> |  |  |[default to 50]
**cursor** | Option<**String**> | `pagination.nextCursor` from the previous page. |  |

### Return type

[**models::ListTrackingSites200Response**](listTrackingSites_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_ad_conversion_associations

> models::RemoveAdConversionAssociations200Response remove_ad_conversion_associations(account_id, destination_id, ad_account_id, campaign_ids)
Remove associated campaigns

Unlinks campaigns from a LinkedIn conversion rule so they stop tracking it.  Pass `adAccountId` and `campaignIds` as query parameters (`campaignIds` is comma-separated).  The route also accepts a JSON body with the same fields, for clients that prefer DELETE-with-body. The documented surface is query-only because some SDK code generators (e.g. Python) collapse query + body parameters with the same name into a single kwarg. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The connected ads account (SocialAccount ID). | [required] |
**destination_id** | **String** |  | [required] |
**ad_account_id** | **String** |  | [required] |
**campaign_ids** | **String** | Comma-separated list of campaign IDs. | [required] |

### Return type

[**models::RemoveAdConversionAssociations200Response**](removeAdConversionAssociations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_conversion_associations

> models::RemoveAdConversionAssociations200Response remove_conversion_associations(account_id, destination_id, ad_account_id, campaign_ids)
Remove associated campaigns

The first path of `DELETE /v1/ads/conversions/destinations/{destinationId}/associations` (`removeAdConversionAssociations`), which does the same with `accountId` as a parameter. It keeps working. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**destination_id** | **String** |  | [required] |
**ad_account_id** | **String** |  | [required] |
**campaign_ids** | **String** | Comma-separated list of campaign IDs. | [required] |

### Return type

[**models::RemoveAdConversionAssociations200Response**](removeAdConversionAssociations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_custom_conversion_goal

> models::RemoveCustomConversionGoal200Response remove_custom_conversion_goal(goal_id, account_id, stage, ad_account_id, customer_id)
Remove a custom conversion goal

Deletes a Google Ads custom conversion goal; switch any campaigns using it to another goal first.  Google refuses (400) while any campaign still uses it: switch those campaigns to another goal first. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**goal_id** | **String** | Google custom conversion goal id | [required] |
**account_id** | **String** | Zernio SocialAccount id (Google Ads) | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |
**ad_account_id** | Option<**String**> | Google customer id. Required when the connection has multiple customers. |  |
**customer_id** | Option<**String**> | Alias of adAccountId |  |

### Return type

[**models::RemoveCustomConversionGoal200Response**](removeCustomConversionGoal_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## restate_event

> models::RestateEvent200Response restate_event(event_id, restate_event_request)
Change a stored event's value

Changes the value of an event you already sent, for a partial refund or an upgrade. Send the corrected total, not a difference.  Zernio stores a new version of the event, so campaign results count the new value at once. It then passes the change to each destination the event reached: Google Ads restates the conversion, and platforms without a correction API report `not_supported` and keep their count. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**event_id** | **String** | The `eventId` the event was sent with. | [required] |
**restate_event_request** | [**RestateEventRequest**](RestateEventRequest.md) |  | [required] |

### Return type

[**models::RestateEvent200Response**](restateEvent_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## retract_event

> models::RetractEvent200Response retract_event(event_id, profile_id)
Retract a stored event

Retracts an event you already sent, for a refund, a cancelled order or a lost deal. It stops counting in campaign results and ad rules.  Each destination the event reached is told where the platform allows it: Google Ads retracts the conversion, and the other platforms report `not_supported` and keep their count. Sending the same `eventId` again stores it anew. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**event_id** | **String** | The `eventId` the event was sent with. | [required] |
**profile_id** | **String** | Profile the event belongs to. | [required] |

### Return type

[**models::RetractEvent200Response**](retractEvent_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## retry_tracking_site_install

> models::CreateTrackingSite201Response retry_tracking_site_install(site_id)
Retry a tracking site's tag install

Runs again the install of a store's or a Google Tag Manager container's tag when it failed, or when it has been pending for over 10 minutes without a result. A site whose install is fine or still running is returned as it is, so a repeated call is safe.  Sites whose line is pasted by hand have no install to retry (409). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |

### Return type

[**models::CreateTrackingSite201Response**](createTrackingSite_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## rotate_tracking_site_key

> models::CreateTrackingSite201Response rotate_tracking_site_key(site_id, idempotency_key)
Rotate a tracking site's key

Issues a new `siteKey`. The old key keeps working for 7 days, so update the snippet on your site within that time.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |
**idempotency_key** | **String** | A unique key per rotation, such as a UUID. | [required] |

### Return type

[**models::CreateTrackingSite201Response**](createTrackingSite_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## send_conversions

> models::SendConversions200Response send_conversions(send_conversions_request)
Send conversion events to one destination (legacy)

Deprecated: use [`POST /v1/events`](https://docs.zernio.com/conversions/send-events) instead. It sends each event once to every saved destination or to the `destinations` you name, retries failures, stores the event and reports what each platform answered. [Move from the old Conversions API](https://docs.zernio.com/products/conversions-api/migrate-to-events) maps every field.  This endpoint keeps working for existing integrations. Every response carries `Deprecation: true` and a `Link` header (`rel=\"deprecation\"`) to that guide.  Sends conversion events, such as purchases or leads, from your server to one ad platform destination so it can attribute and optimize ads.  Relays one or more events to the target ad platform's native Conversions API. The platform is inferred from the provided `accountId`.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing.  ### Supported platforms  - Meta (`metaads`) via Graph API - Google Ads (`googleads`) via Data Manager API `ingestEvents` - LinkedIn (`linkedinads`) via `/rest/conversionEvents` - TikTok (`tiktokads`) via the Offline Events API `/offline/batch/` (OFFLINE conversions only) - OpenAI Ads (`openaiads`) via its Conversions API (a separate host, `bzr.openai.com`) - Pinterest (`pinterestads`) via `POST /v5/ad_accounts/{id}/events` - Reddit (`redditads`) via the Reddit Conversions API (`POST /api/v3/pixels/{pixelId}/conversion_events`) - Microsoft Advertising (`microsoftads`) via offline conversion uploads (`ApplyOfflineConversions`) or the UET Conversions API (`POST https://capi.uet.microsoft.com/v1/{tagId}/events`) - X Ads (`xads`) via the X Conversion API (`POST /12/measurement/conversions/{pixelId}`) - Snapchat (`snapchatads`) via the Snapchat Conversions API (`POST https://tr.snapchat.com/v3/{pixelId}/events`) - Taboola (`taboolaads`) via its S2S postback (`GET https://trc.taboola.com/actions-handler/log/3/s2s-action`), one request per event - Outbrain (`outbrainads`) via its S2S pixel (`GET https://tr.outbrain.com/unifiedPixel`), one request per event - Criteo (`criteoads`) via its S2S website events endpoint (`POST https://widget.criteo.com/m/event`), one request per event - Spotify Ads (`spotifyads`) via the Spotify Conversions API (`POST https://capi.spotify.com/capi-direct/events/`), one request per event - Quora Ads (`quoraads`) via the Quora Conversion API (`POST https://api.quora.com/ads/v0/conversion`), one request per event - Nextdoor Ads (`nextdoorads`) via the Nextdoor Conversions API (`POST https://ads.nextdoor.com/v2/api/conversions/track`), one request per event - AdRoll (`adrollads`) via the AdRoll Conversions and Events API (`POST https://srv.adroll.com/api`), one request per event - Klaviyo (`klaviyo`) via the Events API (`POST https://a.klaviyo.com/api/events`) - Attentive (`attentive`) via the eCommerce and Custom Events APIs - Impact (`impact`) via the Conversions API (`POST /Advertisers/{AccountSID}/Conversions`) - Awin (`awin`) via the Conversion API (`POST /s2s/advertiser/{advertiserId}/orders`) - Campaign Manager 360 (`campaignmanager360`) via the Data Manager API `ingestEvents`, to a Floodlight activity - The Trade Desk (`tradedeskads`) via the Real-Time Conversions API (`POST https://insight.adsrvr.org/track/realtimeconversion`) - Amazon Ads (`amazonads`) via the Amazon Ads Conversions API (`POST /adsApi/v1/create/events`) - HubSpot (`hubspot`): the contact is found by email (created when new) and the conversion is logged as a note on it - Salesforce (`salesforce`): the Lead or Contact is found by email (a Lead is created when new) and the conversion is logged as a completed Task on it - Mailchimp (`mailchimp`): the email is added to the audience as a transactional contact (an existing member keeps its status), tagged with the event name, and the conversion is recorded as a contact event - Custom endpoint (`customendpoint`): your own https URL gets a signed JSON batch (Standard Webhooks signature) with identifiers SHA-256 hashed, connected with `POST /v1/connect/custom-endpoint/credentials`  ### `destinationId` per platform  - Meta: pixel (dataset) ID, e.g. `123456789012345` - Google: conversion action resource name, e.g. `customers/1234567890/conversionActions/987654321` - LinkedIn: conversion rule ID or URN, e.g. `104012` or `urn:lla:llaPartnerConversion:104012` - TikTok: Offline Event Set ID, e.g. `7057103914977558530`. An Offline Event Set has no test mode, so an event with `testCode` is not sent (code `TEST_MODE_UNSUPPORTED`). - OpenAI Ads: pixel wire id (numeric `pixel_id`, distinct from the internal pixel id), as returned by `GET /v1/ads/conversions/destinations` - Pinterest: numeric ad account id, e.g. `549755885175` (Pinterest attributes to the ad account, not to a tag) - Reddit: pixel id, e.g. `a2_abc123`, as returned by `GET /v1/ads/conversions/destinations` (any other shape returns 400) - Microsoft Advertising offline conversion goal, e.g. `accounts/123456789/conversionGoals/987654`. Each event needs `clickIds.msclkid`, an `email` or a `phone`; the goal decides the event type. - Microsoft Advertising UET tag, e.g. `accounts/123456789/uetTags/26012345`. Each event needs `clickIds.msclkid`, an `email` or a `phone`. `eventName` is the event action its goals match (a `PageView` with `sourceUrl` is a page load) and `eventId` dedups with the browser tag. - Microsoft has no test mode: with `testCode`, UET events are sent with ad storage denied, which Microsoft excludes from conversion attribution and retargeting. - X Ads: X Pixel event id, e.g. `tw-rbhhj-rcfms`. Each event needs `clickIds.twclid`, an `email`, a `phone`, or `ipAddress` plus `userAgent`; the event decides the type and `eventId` is sent as `conversion_id`. - Snapchat: the connection's Snap Pixel ID, e.g. `1a2b3c4d-5e6f-4a8b-9c0d-1e2f3a4b5c6d`. Each event needs an `email`, a `phone`, or `ipAddress` plus `userAgent`; website events also need `sourceUrl`. With `testCode`, events go to Snap's validate endpoint and are not recorded. - Taboola: the connection's numeric Taboola Account ID, e.g. `1234567`. Each event needs `clickIds.tblci`. `eventName` is sent as is and must equal the Event Name of a conversion rule in Realize (case-sensitive). Taboola has no test mode, so an event with `testCode` is not sent (code `TEST_MODE_UNSUPPORTED`). - Outbrain: the connection's Outbrain marketer id, e.g. `00f4b02153ee75f3c9dc4fc128ab0419ab`. Each event needs `clickIds.ob_click_id`. `eventName` is sent as is and must equal the name of an Event-Based Conversion in Amplify (case-sensitive). Outbrain has no test mode, so an event with `testCode` is not sent (code `TEST_MODE_UNSUPPORTED`). - Criteo: the connection's numeric Criteo partner ID, e.g. `12345`. Each event needs an `email` (sent SHA-256 hashed), `ipAddress` and `sourceUrl`. Criteo has no test mode, so an event with `testCode` is not sent (code `TEST_MODE_UNSUPPORTED`). - Criteo events: `Purchase` is `trackTransaction`, `AddToCart` `addToCart`, `InitiateCheckout` `beginCheckout`, `AddPaymentInfo` `addPaymentInfo`, `ViewContent` `viewItem`, `PageView` `viewPage`; any other name is refused. `Purchase`, `AddToCart` and `InitiateCheckout` need `items` with `id` and `price`. - Spotify Ads: the connection's Spotify connection ID, a UUID. Each event needs `ipAddress`, an `email` or a `phone` (sent SHA-256 hashed). Events older than 30 days are refused. - Spotify Ads dedup and tests: `eventId` is Spotify's `event_id`, so a server event and the same Spotify Pixel event count once. Spotify has no test mode, so an event with `testCode` is not sent (code `TEST_MODE_UNSUPPORTED`). - Spotify Ads events: `PageView` is `VIEW`, `ViewContent` `PRODUCT`, `AddToCart` `ADD_TO_CART`, `InitiateCheckout` `CHECK_OUT`, `Purchase` `PURCHASE`, `Lead` `LEAD`, `CompleteRegistration` `SIGN_UP`; Spotify's own names (`CUSTOM_EVENT_1` to `CUSTOM_EVENT_5`) pass through; any other name is refused. `Purchase` needs `value` other than 0 and `currency`. - Quora Ads: the connection's numeric Quora Ads Account ID, e.g. `1234567890`. Each event needs `clickIds.qclid`, the Quora click id. The email, phone and IP address are sent unhashed, as Quora takes them; `value` goes in the account's currency, with no currency. - Quora Ads dedup and tests: `eventId` is Quora's `event_id`, so a server event and the same Quora pixel event count once. Quora has no test mode, so an event with `testCode` is not sent (code `TEST_MODE_UNSUPPORTED`). - Quora Ads events: `Lead` is `GenerateLead`; `Purchase`, `CompleteRegistration`, `ViewContent`, `Search`, `AddToCart`, `AddToWishlist`, `InitiateCheckout` and `AddPaymentInfo` keep their names; Quora's own `Generic` and `AppInstall` pass through; any other name is refused. - Nextdoor Ads: the connection's Nextdoor pixel ID. Each event needs `clickIds.ndclid` (the Nextdoor click id), an `email` or a US `phone`. - Nextdoor Ads matching: the email, phone, name, birth date and address are sent SHA-256 hashed; the click id, IP address and user agent as they are. A website event without `sourceUrl` and `userAgent` goes as `other`. - Nextdoor Ads dedup and tests: `eventId` is Nextdoor's `event_id` and the pixel ID its `data_source_id`, so a server event and the same Nextdoor pixel event count once. An event with `testCode` is sent as a Nextdoor test event (`test_event`). - Nextdoor Ads events: `Purchase` is `purchase`, `Lead` `lead`, `CompleteRegistration` `sign_up`, `AddToCart` `add_to_cart`, `InitiateCheckout` `initiate_checkout`, `PageView` `page_view`, `Search` `search`, `ViewContent` `view_content`, `AddToWishlist` `add_to_wishlist`, `Subscribe` `subscribe`; Nextdoor's own names (`custom_conversion_1` to `custom_conversion_10`) pass through; any other name is refused. `Purchase` needs `value` and `currency`. - AdRoll: the connection's Advertisable EID, e.g. `JNMPRDBQL5CVBAIXDLO6JA`. Each event needs `clickIds.adct` (the AdRoll click id) or `clickIds.adroll_fpc` (the `__adroll_fpc` cookie), `ipAddress` and `sourceUrl`; the email is sent SHA-256 hashed. AdRoll has no dedup: send each event once, from the server or the AdRoll Pixel. - AdRoll events: `PageView` is `pageView`, `Search` `productSearch`, `AddToCart` `addToCart` (needs `items` with `id`), `Purchase` `purchase`; AdRoll's own names (`homeView`, `formFill`, `signupTrial` and the rest) pass through; any other name is refused. With `testCode`, events are sent as a dry run, validated and not recorded. - Klaviyo: the connection's Klaviyo account id. Each event needs an unhashed `email`, a `phone` with its country code, or an `externalId`; `eventId` is the `unique_id`. Klaviyo has no test mode, so an event with `testCode` is not sent (code `TEST_MODE_UNSUPPORTED`). - Klaviyo metrics: `Purchase` is `Placed Order`, `InitiateCheckout` `Started Checkout`, `ViewContent` `Viewed Product`, `AddToCart` `Added to Cart`; any other name is a metric of that name. - Attentive: the connection's Attentive company id. `Purchase`, `AddToCart` and `ViewContent` with priced `items` go to the eCommerce endpoints; every other event goes out as a custom event named `eventName`. Each event needs an unhashed `email`, a `phone` with its country code, or an `externalId`. A `testCode` is refused. - Impact: `<program id>:<event type id>`, e.g. `12345:67890`. Each event needs `clickIds.irclickid`, an `externalId` (sent as `CustomerId`) or `platformData.promo_code`; the email is sent SHA-256 hashed. Priced `items` are sent as item lines, otherwise `value` as the order subtotal. A `testCode` is refused: credit a test partner instead. - Awin: the connection's advertiser id. Each event needs `clickIds.awc` (or `platformData.voucher`), `value` and `currency`; `value` is the order amount on the `DEFAULT` commission group (`platformData.commission_group` overrides it). With `testCode`, orders are sent with `isTest` and not tracked. - Attentive and Impact have no test mode, so an event with `testCode` is not sent (code `TEST_MODE_UNSUPPORTED`). - Impact and Awin refuse browsing and funnel steps (`ViewContent`, `AddToCart`, `InitiateCheckout` and the like): they pay a partner for every conversion they get. - Campaign Manager 360: `<floodlightConfigurationId>:<floodlightActivityId>`, e.g. `1234567:7654321`. Each event needs `clickIds.gclid` or `clickIds.dclid` (a hashed email or phone only enhances it); `eventId` is the transaction id Google dedups on. With `testCode`, events are only validated (`validateOnly`) and not recorded. - The Trade Desk: the connection's tracking tag id, e.g. `abc1234`. Each event needs `clickIds.tdid`, `clickIds.uid2` or `clickIds.uid2Token`; `eventId` is sent as `order_id`. TTD has no test mode, so an event with `testCode` is not sent (code `TEST_MODE_UNSUPPORTED`). - Amazon Ads: `<region>:<profileId>:<accountId>:<country>`, e.g. `EU:42:ENTITY1ABC:DE`. Each event needs an `email` or a `phone` (sent hashed); `eventId` is Amazon's dedup key; standard event names keep their name and custom ones are sent as `Custom` (Amazon caps conversion definitions at 100). No test mode: an event with `testCode` is not sent. - HubSpot: the connection's portal id (hub id). Each event needs an unhashed `email`; a new contact also takes `firstName`, `lastName` and `phone`, an existing one is left as it is. - Salesforce: the connection's org id. Each event needs an unhashed `email`, searched among Contacts and unconverted Leads; a new person is created the way the connection creates people (a Lead by default). - HubSpot and Salesforce never get back events whose source they are, and have no test mode: an event with `testCode` is not sent. - Mailchimp: an audience id (`GET /v1/ads/conversions/destinations` lists the key's audiences). Each event needs an unhashed `email`. No test mode: an event with `testCode` is not sent. - Custom endpoint: the connection's endpoint id (`ep_...`). Any event is sent, with or without identifiers. With `testCode`, the batch is sent with `test: true` and `testCode` in its envelope. - Mailchimp event names keep letters, digits, `-` and `_` (anything else becomes `_`), cut to 30 characters, with `value`, `currency`, `source` and `event_id` as properties.  Callers can list valid destinations via `GET /v1/ads/conversions/destinations`.  ### Pinterest notes  - Each event needs an `email`, or `ipAddress` plus `userAgent`. Others are listed in `failures` with code `INVALID_EVENT` and the rest are still sent. - `clickIds.epik` (the `_epik` cookie) is sent as `click_id`. - `actionSource` `web` stays `web`, offline sources become `offline`, and app events need `platformData.action_source` `app_android` or `app_ios`. - Pinterest answers per event, so one bad event does not fail its chunk (failures carry code `PINTEREST_EVENT_FAILED`). - `consent.adUserData: DENIED` sets `opt_out`. - The connected user needs a Business Access role on the ad account (403 otherwise).  ### Reddit notes  - Each event needs a match key: `clickIds.rdt_cid`, `clickIds.rdt_uuid`, `email`, `phone`, `externalId`, or `ipAddress` plus `userAgent`. - Reddit accepts events up to 7 days old. `eventTime` is unix SECONDS (a value more than an hour in the future is refused as milliseconds). - Events failing these checks are listed in `failures` with code `INVALID_EVENT` and the rest are still sent. - Email (lowercased, dots and `+tags` stripped from the local part), phone (E.164 with the leading `+`) and `externalId` are SHA-256 hashed. IP and user agent go plaintext. - `consent.adUserData: DENIED` sends no user fields. - `actionSource` maps to WEBSITE (`web`), APP (`app`) or OTHER, overridable with `platformData.action_source`. `platformData.order_id` is forwarded. - `testCode` is sent as Reddit's `test_id`.  Reddit errors:  - 403 `reconnect_required`: the connection was authorized without the `adsconversions` permission (reconnect via GET /v1/connect/redditads/ads). - 403 `insufficient_permissions`: the Reddit user has no role on the ad account that owns the pixel. - `REDDIT_REJECTED`: Reddit throttling and other rejections, reported per chunk in `failures`.  ### TikTok notes  Two kinds of destination. A TikTok pixel (`destinationId` `pixel:<pixelCode>`, as listed by the destinations endpoint) takes website events through the Events API and honours `testCode`. An offline event set (its numeric id) takes in-store, CRM and call-center conversions; each of those events must carry an email or phone.  The connected TikTok ads account must have granted the Offline Events permission; older grants must reconnect.  ### OpenAI Ads notes  Requires a tracking tag (pixel) to already exist on the account. Returns 422 with code `TRACKING_TAG_REQUIRED` if `POST /v1/accounts/{accountId}/tracking-tags` hasn't been called yet.  ### Hashing  All PII (email, phone, names, external IDs) is hashed with SHA-256 server-side per each platform's normalization spec, including Google's Gmail-specific dot/plus-suffix stripping. Send plaintext.  LinkedIn `externalIds` are passed through as plaintext per LinkedIn's spec; only emails and phones are hashed.  For LinkedIn, the connected account must have been authorized after the Conversions API rollout (the OAuth grant must include `rw_conversions`). Older accounts must reconnect.  ### Batching  Batching is handled automatically. Per-platform caps:  - Meta: 1000 events per request; rejects the entire batch if any event is malformed. - Google: 2000. - LinkedIn: 5000, all-or-nothing per chunk. - OpenAI Ads: 1000 per request. Larger submissions are split into 1000-event chunks, each all-or-nothing (a malformed event fails every event in that chunk, not the whole request). - Reddit: works the same way as OpenAI Ads, in chunks of 1000. - TikTok: 1000. Microsoft: its offline conversion cap per request. X: 500. Other destinations are sent in their platform's own batch size or one event at a time. - An event a platform would refuse (too old, no usable identifier) is listed in `failures` and the rest of its chunk is still sent, except on Google Ads and OpenAI Ads.  ### Limits  - The request body is limited to 4 MB (413 `payload_too_large`), one event to 32 KB of JSON, 16 levels of nesting and 8,192 characters in any text field; `eventName` and `eventId` to 256 characters (400 with the event's index in `param`). - A 503 means Zernio could not take the events right now: send the same request again after `Retry-After`. Destinations skip an event id they already took, so a retry does not double count.  ### Dedup  Pass a stable `eventId` on every event:  - Meta and LinkedIn use it to dedupe against browser-side pixel/Insight Tag events. - Google maps it to `transactionId`. - Reddit receives it as `conversion_id`, its dedup key against Reddit Pixel events.  ### `eventName` per platform  - Meta: free-form. Standard names (Purchase, Lead, ...) match Meta's built-in events; custom strings are accepted. - Google: ignored. The conversion action's category determines the event type. Send the standard name closest to your action for documentation, but the platform will not branch on it. - LinkedIn: ignored. The conversion rule's `type` (LEAD, PURCHASE, etc.) is locked to the destination at rule-creation time. Send the standard name for documentation; LinkedIn does not branch on it. - OpenAI Ads: a fixed subset of standard names maps 1:1 onto OpenAI's own event-type enum: Purchase, Lead, AddToCart, ViewContent, InitiateCheckout, CompleteRegistration, Subscribe, StartTrial, Schedule. Any other standard name or custom string is sent as `type: custom` with the name preserved. - Pinterest: standard names map onto Pinterest's (see below). Any other string is sent as is, so it matches an advertiser defined event of that name.  Pinterest name mapping:  - Purchase = `checkout` - AddToCart = `add_to_cart` - InitiateCheckout = `initiate_checkout` - AddPaymentInfo = `add_payment_info` - Lead = `lead` - CompleteRegistration = `signup` - Subscribe = `subscribe` - ViewContent = `view_content` - Search = `search` - PageView = `page_visit` 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**send_conversions_request** | [**SendConversionsRequest**](SendConversionsRequest.md) |  | [required] |

### Return type

[**models::SendConversions200Response**](sendConversions_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## send_events

> models::SendEvents200Response send_events(send_events_request, idempotency_key)
Send events to every destination

The recommended way to send conversions. Sends conversion events once and forwards them to every destination saved for the profile, ad platforms, CRMs and email, affiliate or custom endpoints alike (see `POST /v1/events/forwarding-rules`), or to the `destinations` given in the request.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing.  ### Forwarding  - Each destination receives the events exactly as `POST /v1/ads/conversions` would send them, so the per-platform notes there (hashing, batching, `eventName` semantics, dedup on `eventId`) apply here too. - A destination saved with `eventNames` only receives events with those names. - One destination failing never blocks the others: each one reports its own result.  ### Consent  Send each visitor's consent on the event (`events[].consent`) or for the whole request (`consent`), as Google Consent Mode's four signals. Zernio applies it per destination for visitors in the EEA, the UK and Switzerland, read from `user.country` (website events use the visitor's country):  - A signal left out counts as `DENIED`. Zernio has no setting to change this. - Every destination other than Google Ads and Google Analytics (Meta, LinkedIn, TikTok, Pinterest, Reddit, X, Snapchat, Microsoft, OpenAI, AppLovin, and the CRM, email, affiliate and custom-endpoint destinations such as HubSpot, Salesforce, Klaviyo and Mailchimp) gets the event only with `adUserData: GRANTED` and neither `adStorage` nor `adPersonalization` `DENIED`. - Google Ads gets every event with `adUserData` and `adPersonalization` set, a missing one as `DENIED`. Google decides what it can use. - Google Analytics gets the event only with `analyticsStorage: GRANTED`, with the same ad signals. - An event left out is reported on its destination as `drops` (with `consent_denied` or `consent_missing`), as `dropped` on `GET /v1/events/{eventId}`, and counted in `GET /v1/events/overview`. It is still stored and counted in your results. - Visitors elsewhere, or with no `user.country`, are sent as before with the consent they carry.  Zernio applies the consent you send; it does not collect it or give legal advice. Profiles created before this rule started (Nov 2026) keep sending as before until they are switched over.  ### Storage  Zernio also stores each event for the profile's reporting.  - Email, phone and `externalId` are stored only as SHA-256 hashes. - `sourceUrl` keeps only its origin, path and attribution parameters (`utm_*`, `zrn`, `zcid`, `gclid`, `gbraid`, `wbraid`, `fbclid`, `ttclid`, `twclid`, `msclkid`, `li_fat_id`, `epik`, `rdt_cid`, `oppref`, `aleid`, `alart`), each also under a `z`-prefixed copy such as `zgclid`. - Events sent with `testCode` are forwarded but not stored. - Sending an event again with the same `eventId` replaces the stored one. - Keep `eventId` the same on every retry of an event, never a new random value per attempt: Zernio skips a repeat with the same `eventName` within 48 hours, while `Idempotency-Key` only covers resending the same request. The source record's id (order, lead or payment id) is the simplest choice. - A stored `Purchase`, `Lead` or `QualifiedLead` tied to one of your campaigns (see `campaign` on each event) counts in `GET /v1/ads/campaign-results` and in ad rules as `sales` and `revenue`, `leads` or `qualified_leads`.  ### Limits  - The request body is limited to 4 MB (413 `payload_too_large`), one event to 32 KB of JSON, 16 levels of nesting and 8,192 characters in any text field; `eventName` and `eventId` to 256 characters (400 with the event's index in `param`). - A 503 means Zernio could not take the events right now: send the same request again after `Retry-After`. Destinations skip an event id they already took, so a retry does not double count. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**send_events_request** | [**SendEventsRequest**](SendEventsRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::SendEvents200Response**](sendEvents_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## send_tracking_site_install_email

> models::SendTrackingSiteInstallEmail200Response send_tracking_site_install_email(site_id, send_tracking_site_install_email_request)
Email a tracking site's install line

Emails the site's snippet, the domain it goes on and a link to the install guide to whoever edits the website, such as a developer or agency.  At most 5 emails per site per hour and 20 per team per day. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |
**send_tracking_site_install_email_request** | [**SendTrackingSiteInstallEmailRequest**](SendTrackingSiteInstallEmailRequest.md) |  | [required] |

### Return type

[**models::SendTrackingSiteInstallEmail200Response**](sendTrackingSiteInstallEmail_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## test_custom_endpoint

> models::TestCustomEndpoint200Response test_custom_endpoint(account_id)
Send a test event to a custom endpoint

Posts one test event (`test: true`, `testCode: ZERNIO_TEST`) to a custom endpoint connection, signed like every delivery, and returns what the endpoint answered. Nothing is stored. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The custom endpoint connection's account ID. | [required] |

### Return type

[**models::TestCustomEndpoint200Response**](testCustomEndpoint_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_conversion_destination

> models::GetAdConversionDestination200Response update_ad_conversion_destination(destination_id, update_ad_conversion_destination_request)
Update a conversion destination

Changes a LinkedIn conversion rule's name, value, attribution windows, or turns it on or off.  Partial-update a conversion rule. LinkedIn-only today. Whitelisted fields: `name`, `enabled`, attribution windows, `valueType`, `value`, `attributionType`. The rule's `type` and parent ad account are intentionally not exposed for update. Recreate the rule if those need to change. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**destination_id** | **String** |  | [required] |
**update_ad_conversion_destination_request** | [**UpdateAdConversionDestinationRequest**](UpdateAdConversionDestinationRequest.md) |  | [required] |

### Return type

[**models::GetAdConversionDestination200Response**](getAdConversionDestination_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_conversion_goals

> models::UpdateAdConversionGoals200Response update_ad_conversion_goals(update_ad_conversion_goals_request)
Update account conversion goals

Turns bidding on or off for a Google Ads account's default conversion goals, which campaigns using account goals follow.  Sets `biddable` on one or more account-default goals, addressed by category and origin, in one mutate. Campaigns that use account-level goals (`goalConfigLevel: CUSTOMER`) follow the change.  Google reports a goal `category` or `origin` newer than the Google Ads API version Zernio uses as `UNKNOWN`. Such a goal cannot be changed through the API.  Sending it in `goals` (or sending `UNSPECIFIED`) is a 400 naming that goal, before Google is called. Leave it out and change it in Google Ads.  Returns the re-read goal list.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_ad_conversion_goals_request** | [**UpdateAdConversionGoalsRequest**](UpdateAdConversionGoalsRequest.md) |  | [required] |

### Return type

[**models::UpdateAdConversionGoals200Response**](updateAdConversionGoals_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_conversion_action

> models::UpdateConversionAction200Response update_conversion_action(action_id, update_conversion_action_request)
Update a conversion action's settings

Changes a Google Ads conversion action's settings, such as primary or secondary, counting, value and lookback windows, or removes or restores it.  Updates a Google Ads conversion action in one mutate, each field sent written on its own update mask leaf so omitted fields keep their value. Send at least one field.  `primaryForGoal` sets `primary_for_goal`: a primary action counts toward its goal's bidding and the Conversions column; a secondary one is observation-only (All conversions). `countingType`, `category`, the value settings (`defaultValue`, `defaultCurrency`, `alwaysUseDefaultValue`) and the click-through / view-through lookback windows map to the same-named conversion_action fields.  `status: REMOVED` removes the action (Google keeps it, with its history, as REMOVED) and must be sent alone; `status: ENABLED` restores a removed action. Google refuses HIDDEN on website actions, so it is not offered.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**action_id** | **String** | Google conversion action id | [required] |
**update_conversion_action_request** | [**UpdateConversionActionRequest**](UpdateConversionActionRequest.md) |  | [required] |

### Return type

[**models::UpdateConversionAction200Response**](updateConversionAction_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_conversion_destination

> models::GetAdConversionDestination200Response update_conversion_destination(account_id, destination_id, update_conversion_destination_request)
Update a conversion destination

The first path of `PATCH /v1/ads/conversions/destinations/{destinationId}` (`updateAdConversionDestination`), which does the same with `accountId` as a parameter. It keeps working. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**destination_id** | **String** |  | [required] |
**update_conversion_destination_request** | [**UpdateConversionDestinationRequest**](UpdateConversionDestinationRequest.md) |  | [required] |

### Return type

[**models::GetAdConversionDestination200Response**](getAdConversionDestination_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_custom_conversion_goal

> models::UpdateCustomConversionGoal200Response update_custom_conversion_goal(goal_id, update_custom_conversion_goal_request)
Update a custom conversion goal

Renames a Google Ads custom conversion goal or replaces the conversion actions in it.  Returns the re-read goal. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**goal_id** | **String** | Google custom conversion goal id | [required] |
**update_custom_conversion_goal_request** | [**UpdateCustomConversionGoalRequest**](UpdateCustomConversionGoalRequest.md) |  | [required] |

### Return type

[**models::UpdateCustomConversionGoal200Response**](updateCustomConversionGoal_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_forwarding_rule

> models::CreateForwardingRule201Response update_forwarding_rule(rule_id, update_forwarding_rule_request)
Update a forwarding rule

Changes the fields you send and keeps the others. Send `eventNameMap: null` to stop renaming, `valueOverride: { \"mode\": \"original\" }` to send the event's own value again, and `valueCondition: null` to forward whatever the value. `eventValues` replaces the whole map; `null` or `{}` clears it.  `apiSecret` replaces the secret of a rule whose destination needs one, such as a Google Analytics data stream's Measurement Protocol API secret. Events that name the stream in `destinations` on `POST /v1/events` use it too.  Before saving, Zernio sends one hit to Google's validation server; Google does not confirm the secret itself, so check GA4 Realtime after the next events. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**rule_id** | **String** | The rule `id`. | [required] |
**update_forwarding_rule_request** | [**UpdateForwardingRuleRequest**](UpdateForwardingRuleRequest.md) |  | [required] |

### Return type

[**models::CreateForwardingRule201Response**](createForwardingRule_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_tracking_site

> models::CreateTrackingSite201Response update_tracking_site(site_id, update_tracking_site_request)
Update a tracking site

Changes the site's name, domains, consent mode, custom subdomain or own-domain path. Send at least one field.  `customHostname` sets a subdomain of the site, such as `t.brand.com`; create the CNAME in `customHostname.dnsRecord`. The snippet switches to it once its status is `active`. `null` removes it.  `proxyPath` serves the tag from a path of the site itself, such as `brand.com/zt`, through a proxy on your server. The response's `proxy.secret` signs what the proxy forwards. `null` removes it.  `googleTagIds` lists the site's own Google tags that the same proxy relays to Google's tag gateway. Load each from its `proxy.googleTags[].src` instead of googletagmanager.com. `null` or an empty list removes them.  `pixels` lists the ad pixels the tag loads for you. In the EEA, UK and Switzerland none loads until the visitor accepts on the site's consent banner. Elsewhere `consentMode` decides. Remove your own copy of each pixel, or it fires twice. `null` or an empty list removes them.  `consentModeBridge` writes the banner's answer into Google Consent Mode v2. The tag reads OneTrust, Cookiebot, Usercentrics, Didomi, Shopify's privacy banner and any IAB TCF v2 banner. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**site_id** | **String** |  | [required] |
**update_tracking_site_request** | [**UpdateTrackingSiteRequest**](UpdateTrackingSiteRequest.md) |  | [required] |

### Return type

[**models::CreateTrackingSite201Response**](createTrackingSite_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

