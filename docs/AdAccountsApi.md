# \AdAccountsApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**add_account_call_assets**](AdAccountsApi.md#add_account_call_assets) | **POST** /v1/ads/accounts/call-assets | Add account call assets
[**add_account_callouts**](AdAccountsApi.md#add_account_callouts) | **POST** /v1/ads/accounts/callouts | Add account callouts
[**add_account_sitelinks**](AdAccountsApi.md#add_account_sitelinks) | **POST** /v1/ads/accounts/sitelinks | Add account sitelinks
[**add_account_structured_snippets**](AdAccountsApi.md#add_account_structured_snippets) | **POST** /v1/ads/accounts/structured-snippets | Add account snippets
[**answer_managed_ads_info_request**](AdAccountsApi.md#answer_managed_ads_info_request) | **POST** /v1/ads/managed/enrollment/info-answer | Answer the review's request for a detail
[**ask_managed_ads_owner**](AdAccountsApi.md#ask_managed_ads_owner) | **POST** /v1/ads/managed/enrollment/ask-owner | Ask an owner to finish the application
[**assign_ad_account_user**](AdAccountsApi.md#assign_ad_account_user) | **POST** /v1/ads/accounts/users | Assign a user to an ad account
[**assign_page_user**](AdAccountsApi.md#assign_page_user) | **POST** /v1/ads/page-users | Assign a user to a Page
[**attach_ad_label**](AdAccountsApi.md#attach_ad_label) | **POST** /v1/ads/labels/{labelId}/assignments | Attach a Google Ads label
[**change_managed_ads_contact_email**](AdAccountsApi.md#change_managed_ads_contact_email) | **POST** /v1/ads/managed/enrollment/contact-email | Deprecated; update a pending application's contact email without sending a code
[**check_managed_ad_account_page**](AdAccountsApi.md#check_managed_ad_account_page) | **POST** /v1/connect/{platform}/zernio-managed/{managedAdAccountId}/page/check | Re-check the Page step now
[**check_managed_merchant_center**](AdAccountsApi.md#check_managed_merchant_center) | **POST** /v1/connect/{platform}/zernio-managed/{managedAdAccountId}/merchant-center/check | Check the Merchant Center website now
[**close_managed_ad_account**](AdAccountsApi.md#close_managed_ad_account) | **POST** /v1/ads/accounts/{accountId}/close | Close an ad account by Zernio
[**connect_managed_ad_account_conversions**](AdAccountsApi.md#connect_managed_ad_account_conversions) | **POST** /v1/connect/{platform}/zernio-managed/{managedAdAccountId}/conversions | Connect conversion tracking to an ad account by Zernio
[**connect_managed_ad_account_page**](AdAccountsApi.md#connect_managed_ad_account_page) | **POST** /v1/connect/{platform}/zernio-managed/{managedAdAccountId}/page | Connect a Page to a Meta ad account by Zernio
[**create_ad_account**](AdAccountsApi.md#create_ad_account) | **POST** /v1/ads/accounts | Create ad account
[**create_ad_label**](AdAccountsApi.md#create_ad_label) | **POST** /v1/ads/labels | Create a Google Ads label
[**create_ad_negative_keyword_list**](AdAccountsApi.md#create_ad_negative_keyword_list) | **POST** /v1/ads/accounts/negative-keyword-lists | Create a negative keyword list
[**create_custom_conversion**](AdAccountsApi.md#create_custom_conversion) | **POST** /v1/accounts/{accountId}/custom-conversions | Create custom conversion
[**create_high_demand_period**](AdAccountsApi.md#create_high_demand_period) | **POST** /v1/ads/high-demand-periods | Schedule a budget increase
[**create_managed_ad_account_page_portfolio**](AdAccountsApi.md#create_managed_ad_account_page_portfolio) | **POST** /v1/connect/{platform}/zernio-managed/{managedAdAccountId}/page/portfolio | Create a business portfolio for the Page
[**create_managed_ads_document_upload**](AdAccountsApi.md#create_managed_ads_document_upload) | **POST** /v1/ads/managed/enrollment/document | Get an upload link for a verification document
[**create_managed_ads_enrollment**](AdAccountsApi.md#create_managed_ads_enrollment) | **POST** /v1/ads/managed/enrollment | Apply for ad accounts by Zernio
[**create_value_rule_set**](AdAccountsApi.md#create_value_rule_set) | **POST** /v1/ads/value-rule-sets | Create a value rule set
[**create_zernio_managed_ad_account**](AdAccountsApi.md#create_zernio_managed_ad_account) | **POST** /v1/connect/{platform}/zernio-managed | Open an ad account by Zernio
[**delete_ad_comment**](AdAccountsApi.md#delete_ad_comment) | **DELETE** /v1/ads/{adId}/comments/{commentId} | Delete an ad comment
[**delete_ad_negative_keyword_list**](AdAccountsApi.md#delete_ad_negative_keyword_list) | **DELETE** /v1/ads/accounts/negative-keyword-lists/{listId} | Delete a negative keyword list
[**delete_value_rule_set**](AdAccountsApi.md#delete_value_rule_set) | **DELETE** /v1/ads/value-rule-sets/{valueRuleSetId} | Delete a value rule set
[**detach_ad_label**](AdAccountsApi.md#detach_ad_label) | **DELETE** /v1/ads/labels/{labelId}/assignments | Detach a Google Ads label
[**dispute_managed_ad_review**](AdAccountsApi.md#dispute_managed_ad_review) | **POST** /v1/ads/managed/reviews/{adId}/dispute | Ask a person to review an ad
[**edit_ad_negative_keyword_list_keywords**](AdAccountsApi.md#edit_ad_negative_keyword_list_keywords) | **PATCH** /v1/ads/accounts/negative-keyword-lists/{listId}/keywords | Add or remove negative list keywords
[**get_ad_account_billing**](AdAccountsApi.md#get_ad_account_billing) | **GET** /v1/ads/accounts/billing | Get ad account billing
[**get_ad_account_finance**](AdAccountsApi.md#get_ad_account_finance) | **GET** /v1/ads/accounts/finance | Ad account finances
[**get_ad_account_health**](AdAccountsApi.md#get_ad_account_health) | **GET** /v1/ads/accounts/health | Check an ad account before creating ads
[**get_ad_account_hierarchy**](AdAccountsApi.md#get_ad_account_hierarchy) | **GET** /v1/ads/accounts/hierarchy | Get manager account hierarchy
[**get_ad_account_live_entities**](AdAccountsApi.md#get_ad_account_live_entities) | **GET** /v1/ads/accounts/live | Read an ad account's campaigns and ad sets live
[**get_ad_budget**](AdAccountsApi.md#get_ad_budget) | **GET** /v1/ads/budget | Get the ad budget of ad accounts by Zernio
[**get_ad_comments**](AdAccountsApi.md#get_ad_comments) | **GET** /v1/ads/{adId}/comments | List comments on an ad
[**get_ad_negative_keyword_list**](AdAccountsApi.md#get_ad_negative_keyword_list) | **GET** /v1/ads/accounts/negative-keyword-lists/{listId} | Get a negative keyword list
[**get_ad_spend_statement**](AdAccountsApi.md#get_ad_spend_statement) | **GET** /v1/ads/spend-statement | Get the ad spend statement
[**get_ads_activity_log**](AdAccountsApi.md#get_ads_activity_log) | **GET** /v1/ads/activity | Ad account change / audit log
[**get_dsa_defaults**](AdAccountsApi.md#get_dsa_defaults) | **GET** /v1/ads/dsa-defaults | Get ad account DSA defaults
[**get_dsa_recommendations**](AdAccountsApi.md#get_dsa_recommendations) | **GET** /v1/ads/dsa-recommendations | Get DSA recommendations
[**get_ios_fourteen_campaign_limits**](AdAccountsApi.md#get_ios_fourteen_campaign_limits) | **GET** /v1/ads/ios-fourteen-campaign-limits | Get iOS 14 campaign limits
[**get_managed_ad_account_page**](AdAccountsApi.md#get_managed_ad_account_page) | **GET** /v1/connect/{platform}/zernio-managed/{managedAdAccountId}/page | Get the Page step of a Meta ad account by Zernio
[**get_managed_ads_capabilities**](AdAccountsApi.md#get_managed_ads_capabilities) | **GET** /v1/ads/managed/capabilities | What ad accounts by Zernio cannot run
[**get_managed_ads_enrollment**](AdAccountsApi.md#get_managed_ads_enrollment) | **GET** /v1/ads/managed/enrollment | Get the application for ad accounts by Zernio
[**get_managed_app_authorization**](AdAccountsApi.md#get_managed_app_authorization) | **GET** /v1/ads/managed/app-authorization | Check a Meta app's authorization of an ad account by Zernio
[**get_managed_merchant_center**](AdAccountsApi.md#get_managed_merchant_center) | **GET** /v1/connect/{platform}/zernio-managed/{managedAdAccountId}/merchant-center | Get the Merchant Center of a Google ad account by Zernio
[**get_value_rule_set**](AdAccountsApi.md#get_value_rule_set) | **GET** /v1/ads/value-rule-sets/{valueRuleSetId} | Read a value rule set
[**hide_ad_comment**](AdAccountsApi.md#hide_ad_comment) | **POST** /v1/ads/{adId}/comments/{commentId}/hide | Hide or unhide an ad comment
[**invite_ad_account_to_manager**](AdAccountsApi.md#invite_ad_account_to_manager) | **POST** /v1/ads/accounts/manager-links | Invite a client account to a manager
[**invite_ad_account_user**](AdAccountsApi.md#invite_ad_account_user) | **POST** /v1/ads/accounts/user-invitations | Invite a user to an ad account by email
[**keep_managed_ad_account**](AdAccountsApi.md#keep_managed_ad_account) | **POST** /v1/ads/accounts/{accountId}/keep | Keep an unused ad account by Zernio
[**list_account_call_assets**](AdAccountsApi.md#list_account_call_assets) | **GET** /v1/ads/accounts/call-assets | List account call assets
[**list_account_callouts**](AdAccountsApi.md#list_account_callouts) | **GET** /v1/ads/accounts/callouts | List account callouts
[**list_account_sitelinks**](AdAccountsApi.md#list_account_sitelinks) | **GET** /v1/ads/accounts/sitelinks | List account sitelinks
[**list_account_structured_snippets**](AdAccountsApi.md#list_account_structured_snippets) | **GET** /v1/ads/accounts/structured-snippets | List account snippets
[**list_ad_account_user_invitation_approvals**](AdAccountsApi.md#list_ad_account_user_invitation_approvals) | **GET** /v1/ads/accounts/user-invitations/pending-approvals | List invitations awaiting multi-party approval
[**list_ad_account_user_invitations**](AdAccountsApi.md#list_ad_account_user_invitations) | **GET** /v1/ads/accounts/user-invitations | List user access invitations
[**list_ad_account_users**](AdAccountsApi.md#list_ad_account_users) | **GET** /v1/ads/accounts/users | Ad account users
[**list_ad_accounts**](AdAccountsApi.md#list_ad_accounts) | **GET** /v1/ads/accounts | List ad accounts
[**list_ad_labels**](AdAccountsApi.md#list_ad_labels) | **GET** /v1/ads/labels | List ad labels
[**list_ad_negative_keyword_lists**](AdAccountsApi.md#list_ad_negative_keyword_lists) | **GET** /v1/ads/accounts/negative-keyword-lists | List negative keyword lists
[**list_ad_studies**](AdAccountsApi.md#list_ad_studies) | **GET** /v1/ads/studies | A/B tests and lift studies
[**list_ads_business_centers**](AdAccountsApi.md#list_ads_business_centers) | **GET** /v1/ads/business-centers | List TikTok Business Centers
[**list_ads_instagram_accounts**](AdAccountsApi.md#list_ads_instagram_accounts) | **GET** /v1/ads/instagram-accounts | List Instagram ad identities
[**list_ads_instagram_posts**](AdAccountsApi.md#list_ads_instagram_posts) | **GET** /v1/ads/instagram-posts | List Instagram posts to boost
[**list_advertisable_applications**](AdAccountsApi.md#list_advertisable_applications) | **GET** /v1/ads/advertisable-applications | List advertisable apps
[**list_custom_conversions**](AdAccountsApi.md#list_custom_conversions) | **GET** /v1/accounts/{accountId}/custom-conversions | List custom conversions
[**list_high_demand_periods**](AdAccountsApi.md#list_high_demand_periods) | **GET** /v1/ads/high-demand-periods | List high-demand periods
[**list_managed_ad_reviews**](AdAccountsApi.md#list_managed_ad_reviews) | **GET** /v1/ads/managed/reviews | List the Zernio check of ads
[**list_meta_business_users**](AdAccountsApi.md#list_meta_business_users) | **GET** /v1/ads/businesses/users | Business users
[**list_meta_businesses**](AdAccountsApi.md#list_meta_businesses) | **GET** /v1/ads/businesses | Businesses list
[**list_page_users**](AdAccountsApi.md#list_page_users) | **GET** /v1/ads/page-users | Page users of a business
[**list_tik_tok_ad_pixels**](AdAccountsApi.md#list_tik_tok_ad_pixels) | **GET** /v1/ads/pixels | List TikTok ad pixels
[**list_value_rule_sets**](AdAccountsApi.md#list_value_rule_sets) | **GET** /v1/ads/value-rule-sets | List value rule sets
[**pause_managed_ad_account**](AdAccountsApi.md#pause_managed_ad_account) | **POST** /v1/ads/accounts/{accountId}/pause | Pause an ad account by Zernio
[**prefill_managed_ads_enrollment**](AdAccountsApi.md#prefill_managed_ads_enrollment) | **POST** /v1/ads/managed/enrollment/prefill | Look up the business in a public registry
[**recheck_managed_ad_review**](AdAccountsApi.md#recheck_managed_ad_review) | **POST** /v1/ads/managed/reviews/{adId}/recheck | Ask for a recheck of a paused ad
[**remove_account_call_asset**](AdAccountsApi.md#remove_account_call_asset) | **DELETE** /v1/ads/accounts/call-assets | Remove account call asset
[**remove_account_callout**](AdAccountsApi.md#remove_account_callout) | **DELETE** /v1/ads/accounts/callouts | Remove account callout
[**remove_account_sitelink**](AdAccountsApi.md#remove_account_sitelink) | **DELETE** /v1/ads/accounts/sitelinks | Remove account sitelink
[**remove_account_structured_snippet**](AdAccountsApi.md#remove_account_structured_snippet) | **DELETE** /v1/ads/accounts/structured-snippets | Remove account snippet
[**remove_ad_account_user**](AdAccountsApi.md#remove_ad_account_user) | **DELETE** /v1/ads/accounts/users | Remove a user from an ad account
[**remove_ad_label**](AdAccountsApi.md#remove_ad_label) | **DELETE** /v1/ads/labels/{labelId} | Remove a Google Ads label
[**remove_page_user**](AdAccountsApi.md#remove_page_user) | **DELETE** /v1/ads/page-users | Remove a user from a Page
[**replace_ad_negative_keyword_list_keywords**](AdAccountsApi.md#replace_ad_negative_keyword_list_keywords) | **PUT** /v1/ads/accounts/negative-keyword-lists/{listId}/keywords | Replace negative list keywords
[**reply_to_ad_comment**](AdAccountsApi.md#reply_to_ad_comment) | **POST** /v1/ads/{adId}/comments/{commentId}/reply | Reply to an ad comment
[**resend_managed_ads_verification**](AdAccountsApi.md#resend_managed_ads_verification) | **POST** /v1/ads/managed/enrollment/resend-verification | Deprecated no-op; email verification codes are no longer sent
[**resume_managed_ad_account**](AdAccountsApi.md#resume_managed_ad_account) | **POST** /v1/ads/accounts/{accountId}/resume | Resume an ad account by Zernio
[**revoke_ad_account_user_invitation**](AdAccountsApi.md#revoke_ad_account_user_invitation) | **DELETE** /v1/ads/accounts/user-invitations | Revoke a user access invitation
[**set_managed_ad_account_monthly_cap**](AdAccountsApi.md#set_managed_ad_account_monthly_cap) | **PUT** /v1/ads/accounts/{accountId}/monthly-cap | Set the monthly cap of an ad account by Zernio
[**set_up_ad_account_billing**](AdAccountsApi.md#set_up_ad_account_billing) | **POST** /v1/ads/accounts/billing | Set up ad account billing (monthly invoicing)
[**start_managed_merchant_center**](AdAccountsApi.md#start_managed_merchant_center) | **POST** /v1/connect/{platform}/zernio-managed/{managedAdAccountId}/merchant-center | Set up Merchant Center for a Google ad account by Zernio
[**stop_managed_ad_account_spend**](AdAccountsApi.md#stop_managed_ad_account_spend) | **POST** /v1/ads/accounts/{accountId}/stop-spend | Stop all ad spend on an ad account by Zernio
[**update_account_call_assets**](AdAccountsApi.md#update_account_call_assets) | **PUT** /v1/ads/accounts/call-assets | Update account call assets
[**update_account_callouts**](AdAccountsApi.md#update_account_callouts) | **PUT** /v1/ads/accounts/callouts | Update account callouts
[**update_account_sitelinks**](AdAccountsApi.md#update_account_sitelinks) | **PUT** /v1/ads/accounts/sitelinks | Update account sitelinks
[**update_account_structured_snippets**](AdAccountsApi.md#update_account_structured_snippets) | **PUT** /v1/ads/accounts/structured-snippets | Update account snippets
[**update_ad_account**](AdAccountsApi.md#update_ad_account) | **PATCH** /v1/ads/accounts | Update ad account settings
[**update_ad_account_manager_link**](AdAccountsApi.md#update_ad_account_manager_link) | **PATCH** /v1/ads/accounts/manager-links | Accept, decline, cancel or end a manager link
[**update_ad_label**](AdAccountsApi.md#update_ad_label) | **PATCH** /v1/ads/labels/{labelId} | Update a Google Ads label
[**update_ad_negative_keyword_list**](AdAccountsApi.md#update_ad_negative_keyword_list) | **PUT** /v1/ads/accounts/negative-keyword-lists/{listId} | Rename a negative keyword list
[**update_managed_ads_enrollment**](AdAccountsApi.md#update_managed_ads_enrollment) | **PATCH** /v1/ads/managed/enrollment | Add verification details to the application
[**update_value_rule_set**](AdAccountsApi.md#update_value_rule_set) | **PUT** /v1/ads/value-rule-sets/{valueRuleSetId} | Replace a value rule set
[**verify_managed_ads_contact_email**](AdAccountsApi.md#verify_managed_ads_contact_email) | **POST** /v1/ads/managed/enrollment/verify-email | Deprecated no-op; email verification codes are no longer required
[**withdraw_ad_account_user_invitation_approval**](AdAccountsApi.md#withdraw_ad_account_user_invitation_approval) | **DELETE** /v1/ads/accounts/user-invitations/pending-approvals | Withdraw an invitation awaiting multi-party approval



## add_account_call_assets

> models::AddAccountCallAssets201Response add_account_call_assets(add_account_call_assets_request)
Add account call assets

Creates call assets (phone numbers) and attaches them at account level in Google Ads so they can show on ads across all campaigns.  Creates assets and customer_asset links for this Google customer. Links apply at account level. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**add_account_call_assets_request** | [**AddAccountCallAssetsRequest**](AddAccountCallAssetsRequest.md) |  | [required] |

### Return type

[**models::AddAccountCallAssets201Response**](addAccountCallAssets_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## add_account_callouts

> models::AddAccountCallouts201Response add_account_callouts(add_account_callouts_request)
Add account callouts

Creates callouts and attaches them at account level in Google Ads so they can show on ads across all campaigns.  Creates assets and customer_asset links for this Google customer. Links apply at account level. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**add_account_callouts_request** | [**AddAccountCalloutsRequest**](AddAccountCalloutsRequest.md) |  | [required] |

### Return type

[**models::AddAccountCallouts201Response**](addAccountCallouts_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## add_account_sitelinks

> models::AddAccountSitelinks201Response add_account_sitelinks(add_account_sitelinks_request)
Add account sitelinks

Creates sitelinks and attaches them at account level in Google Ads so they can show on ads across all campaigns.  Creates assets and customer_asset links for this Google customer. Links apply at account level. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**add_account_sitelinks_request** | [**AddAccountSitelinksRequest**](AddAccountSitelinksRequest.md) |  | [required] |

### Return type

[**models::AddAccountSitelinks201Response**](addAccountSitelinks_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## add_account_structured_snippets

> models::AddAccountStructuredSnippets201Response add_account_structured_snippets(add_account_structured_snippets_request)
Add account snippets

Creates structured snippets and attaches them at account level in Google Ads so they can show on ads across all campaigns.  Creates assets and customer_asset links for this Google customer. Links apply at account level. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**add_account_structured_snippets_request** | [**AddAccountStructuredSnippetsRequest**](AddAccountStructuredSnippetsRequest.md) |  | [required] |

### Return type

[**models::AddAccountStructuredSnippets201Response**](addAccountStructuredSnippets_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## answer_managed_ads_info_request

> models::UpdateManagedAdsEnrollment200Response answer_managed_ads_info_request(answer_managed_ads_info_request_request)
Answer the review's request for a detail

Answers the detail Zernio's review asked for on a pending application (`enrollment.infoRequest`). The answer goes to the person deciding the application; answering again replaces it.  ### Errors  - 409 `invalid_resource_state`: the application is not waiting for a detail from you, or `requestId` is not the question asked now.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. Needs an owner or billing admin with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**answer_managed_ads_info_request_request** | [**AnswerManagedAdsInfoRequestRequest**](AnswerManagedAdsInfoRequestRequest.md) |  | [required] |

### Return type

[**models::UpdateManagedAdsEnrollment200Response**](updateManagedAdsEnrollment_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## ask_managed_ads_owner

> models::AskManagedAdsOwner200Response ask_managed_ads_owner()
Ask an owner to finish the application

Emails the workspace's owner and billing admins a link to finish the application for ad accounts by Zernio, which needs someone who manages billing. Any member may ask (not with a profile-scoped key). `asked` is the number of emails sent; a person asked in the last day is skipped.  ### Errors  - 409 `invalid_resource_state`: the application is already submitted or approved, or nobody else could be asked (you manage billing, so finish it yourself). - 429 `rate_limited`: once an hour per workspace.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::AskManagedAdsOwner200Response**](askManagedAdsOwner_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## assign_ad_account_user

> models::AssignAdAccountUser201Response assign_ad_account_user(assign_ad_account_user_request)
Assign a user to an ad account

Gives a person in your business portfolio access to a Meta ad account, as admin, advertiser, analyst or draft editor.  `MANAGE` is admin, `ADVERTISE` creates and edits ads, `ANALYZE` reads reports, `DRAFT` edits drafts only. Assigning an already assigned user replaces their task set. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**assign_ad_account_user_request** | [**AssignAdAccountUserRequest**](AssignAdAccountUserRequest.md) |  | [required] |

### Return type

[**models::AssignAdAccountUser201Response**](assignAdAccountUser_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## assign_page_user

> models::AssignPageUser201Response assign_page_user(assign_page_user_request)
Assign a user to a Page

Gives a person in your business portfolio tasks on a Facebook Page, such as advertising, so they can run ads for it.  The Page can be one the portfolio owns or was granted as a partner. Meta does not assign partner admins automatically, so after an owner shares a Page the partner calls this for the people whose tokens will advertise for it.  - `ADVERTISE` is what ad creation needs. - Assigning an already assigned user replaces their task set. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**assign_page_user_request** | [**AssignPageUserRequest**](AssignPageUserRequest.md) |  | [required] |

### Return type

[**models::AssignPageUser201Response**](assignPageUser_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## attach_ad_label

> models::AttachAdLabel200Response attach_ad_label(label_id, google_ad_label_assignments)
Attach a Google Ads label

Attaches a Google Ads label to campaigns, ad groups, ads and keywords in one call, skipping any that already have it.  The label goes to campaigns, ad groups, ads and keywords (Google CampaignLabel, AdGroupLabel, AdGroupAdLabel and AdGroupCriterionLabel) in one mutate.  Idempotent: a target that already carries the label is counted in `unchanged` instead of failing the call.  ### Ids  All ids are Google's own. Ads and keywords use the composite id Google puts in their resource names:  - Ads: `{adGroupId}~{adId}` - Keywords: `{adGroupId}~{criterionId}` (the tail of `resourceName` on `GET /v1/ads/keywords`) 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**label_id** | **String** | Google label id | [required] |
**google_ad_label_assignments** | [**GoogleAdLabelAssignments**](GoogleAdLabelAssignments.md) |  | [required] |

### Return type

[**models::AttachAdLabel200Response**](attachAdLabel_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## change_managed_ads_contact_email

> models::ChangeManagedAdsContactEmail200Response change_managed_ads_contact_email(change_managed_ads_contact_email_request)
Deprecated; update a pending application's contact email without sending a code

Deprecated. Updates the contact email on a pending application without sending any verification code or changing approval status.  ### Errors  - 400 `missing_required_field` on `enrollmentId` (`details.reason: enrollment_required`): several businesses qualify; send `enrollmentId`. `details.enrollments` lists them. - 409 `invalid_resource_state`: the application is no longer pending.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. Needs an owner or billing admin with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**change_managed_ads_contact_email_request** | [**ChangeManagedAdsContactEmailRequest**](ChangeManagedAdsContactEmailRequest.md) |  | [required] |

### Return type

[**models::ChangeManagedAdsContactEmail200Response**](changeManagedAdsContactEmail_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## check_managed_ad_account_page

> models::ConnectManagedAdAccountPage200Response check_managed_ad_account_page(platform, managed_ad_account_id)
Re-check the Page step now

Runs a pending Page share again now, after a Facebook reconnect or an approval in Business Settings, instead of waiting for the 15-minute re-check.  - 429 `rate_limited`: Zernio checked this Page a moment ago. Try again in a minute.  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace, and for an account you cannot reach. Needs an owner or billing admin of that workspace with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**platform** | **String** |  | [required] |
**managed_ad_account_id** | **String** | The ad account by Zernio's id. | [required] |

### Return type

[**models::ConnectManagedAdAccountPage200Response**](connectManagedAdAccountPage_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## check_managed_merchant_center

> models::StartManagedMerchantCenter200Response check_managed_merchant_center(platform, managed_ad_account_id)
Check the Merchant Center website now

Checks the website now, after you added the meta tag or the DNS record, and finishes the Merchant Center setup as far as it can: verify, claim, product source, link to the ad account. `lastError` says what stopped it.  - 404 `resource_not_found`: the Merchant Center was not started yet.  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace, and for an account you cannot reach. Needs an owner or billing admin of that workspace with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**platform** | **String** |  | [required] |
**managed_ad_account_id** | **String** | The ad account by Zernio's id. | [required] |

### Return type

[**models::StartManagedMerchantCenter200Response**](startManagedMerchantCenter_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## close_managed_ad_account

> models::SetManagedAdAccountMonthlyCap200Response close_managed_ad_account(account_id)
Close an ad account by Zernio

Closes an ad account by Zernio and stops ads immediately. Late network spend is charged during about 72 hours of settling; then the account closes and leaves your profile. An account that never spent and never held a campaign closes right away. Works on running, paused or suspended accounts.  Unspent money stays in your balance. Repeating it answers the account as it stands; it cannot be undone.  ### Errors  - 400 `invalid_field_value` on `accountId`: not an ad account by Zernio. - 409 `invalid_resource_state`: the account is still being created. Close it once it is open.  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace. Needs an owner or billing admin of that workspace with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ads account id of the ad account by Zernio. | [required] |

### Return type

[**models::SetManagedAdAccountMonthlyCap200Response**](setManagedAdAccountMonthlyCap_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_managed_ad_account_conversions

> models::ConnectManagedAdAccountConversions200Response connect_managed_ad_account_conversions(platform, managed_ad_account_id)
Connect conversion tracking to an ad account by Zernio

Sends the profile's tracked sales and leads to this ad account by Zernio too, now, and answers where its conversions stand after. Zernio already tries this when the account opens; call it after adding the tracking tag, or to retry.  - `connected`: conversions reach the account. Already connected answers as it stands. - `needs_tag`: the profile tracks no site yet. Add the tracking tag, then call it again. - `not_connected`: `reason` says why.  ### Errors  - 409 `invalid_resource_state`: the account is not open yet. - On Google, when Google refuses every conversion action, the call fails with Google's error and nothing is connected.  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace, and for an account you cannot reach. Needs an owner or billing admin of that workspace with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**platform** | **String** |  | [required] |
**managed_ad_account_id** | **String** | The ad account by Zernio's id. | [required] |

### Return type

[**models::ConnectManagedAdAccountConversions200Response**](connectManagedAdAccountConversions_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## connect_managed_ad_account_page

> models::ConnectManagedAdAccountPage200Response connect_managed_ad_account_page(platform, managed_ad_account_id, connect_managed_ad_account_page_request)
Connect a Page to a Meta ad account by Zernio

Shares your Facebook Page with Zernio's business portfolio through your own Facebook connection, so the account's ads can run as it.  `approved` at once when Meta allows it; otherwise `pending` with the one step left in `nextAction`. Zernio re-checks a pending share every 15 minutes. `pageId` defaults to the profile's only connected Page.  ### Errors  - 400 `missing_required_field` on `pageId`: more than one Page is connected; name one. - 409 `invalid_resource_state`: the account is still opening or no longer delivers, it already runs ads as another Page or was opened for one (`endAdvertiserId`), or Zernio asked for another Page less than a day ago. - 422 `linked_account_required`: the Page is not connected (Facebook, or Instagram through Facebook Login) on the account's profile. `details.candidates` lists the Pages that are.  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace, and for an account you cannot reach. Needs an owner or billing admin of that workspace with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**platform** | **String** |  | [required] |
**managed_ad_account_id** | **String** | The ad account by Zernio's id. | [required] |
**connect_managed_ad_account_page_request** | Option<[**ConnectManagedAdAccountPageRequest**](ConnectManagedAdAccountPageRequest.md)> |  |  |

### Return type

[**models::ConnectManagedAdAccountPage200Response**](connectManagedAdAccountPage_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_ad_account

> models::CreateAdAccount200Response create_ad_account(create_ad_account_request, idempotency_key)
Create ad account

Creates a new Meta ad account in the user's own business portfolio, or a Google Ads client account under a manager (MCC) account the connection reaches. Billing must then be set up on the platform.  **Meta** (omit `platform` or send `meta`).  Creates a durable Meta ad account in the end user's own business portfolio using their connected Meta Ads token.  ### Meta requirements  - An active metaads accountId - Ads access - business_management permission - Business admin access  Discover portfolios with GET /v1/ads/businesses. System-user tokens may return an empty businesses list; supply the known business ID in that case.  ### Meta billing and limits  The self-serve account starts without a payment method. The user must add a payment method in Ads Manager before ads can deliver. Zernio cannot add payment methods.  Meta may require business verification and limits how many accounts a business can create. Closing an account does not guarantee more capacity. An ad account cannot truly be deleted, even after closing it and removing it from a business.  ### Meta fields  - timezoneId is Meta's numeric ID, not an IANA timezone name. Select it from https://developers.facebook.com/docs/marketing-api/reference/ad-account/timezone-ids/. For example, 1 is America/Los_Angeles. - Meta validates supported currencies and IDs. - endAdvertiser, mediaAgency and partner default to NONE for the self-serve flow.  ### Meta connection scope  The new account is added atomically to an existing scoped ad-account allowlist. Unrestricted connections stay unrestricted. Reconnecting the same Meta identity preserves this scope unless a caller explicitly replaces it.  Discovery is nudged immediately. Use the returned adAccountId with the existing ads endpoints.  ### Meta retries and failures  Zernio never retries creation. Send an Idempotency-Key to make a resend safe: the same key and body replay the original 201 without creating again. Without a key every request creates a new account. Unknown body fields are rejected. The Meta flow has no validateOnly or dry-run option.  - After a timeout or a 502 with details.creationStatus=unknown, check the business in Ads Manager before attempting another creation. An Idempotency-Key does not cover that 502. - A 201 with connectionUpdated=false means the account exists but needs reconnecting via GET /v1/connect/facebook/ads, with adAccountIds containing the returned ID and the previous scoped IDs. Do not repeat the create call.  **Google** (send `platform: google`).  Google only creates accounts through a manager account. The new client account is created under `managerCustomerId`, which must be a manager the Google user behind the googleads `accountId` reaches (directly or as a sub-manager). List them with GET /v1/ads/accounts/hierarchy.  Whose manager it is (the integrator's or the end user's) is the caller's choice: pass the connection that reaches it.  ### Google fields and limits  - `currency` (ISO 4217) and `timeZone` (IANA name, for example Europe/Madrid) cannot be changed after creation. - The account starts without billing: set it up in Google Ads before ads can serve. - Google caps how many accounts a manager can create and how many active client accounts it can hold.  ### Google result and retries  The new customer is added to the connection (and to a scoped connection's allowlist). Discovery is nudged immediately, and the returned adAccountId works with every other ads endpoint.  `validateOnly: true` asks Google to validate the request without creating anything and returns 200.  Zernio never retries creation. Send an Idempotency-Key to make a resend safe: the same key and body replay the original 201 without creating again. Without a key every request creates a new account.  - A validateOnly call and the real create need different keys. - After a 502 with details.creationStatus=unknown, check the manager in Google Ads before trying again: an Idempotency-Key does not cover that 502. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_ad_account_request** | [**CreateAdAccountRequest**](CreateAdAccountRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::CreateAdAccount200Response**](createAdAccount_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_ad_label

> models::CreateAdLabel201Response create_ad_label(create_ad_label_request)
Create a Google Ads label

Creates a Google Ads label you can then attach to campaigns, ad groups, ads and keywords to organize and filter them.  Attach it to campaigns, ad groups, ads and keywords with `POST /v1/ads/labels/{labelId}/assignments`. Label names are unique per customer; a duplicate is a 400. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_ad_label_request** | [**CreateAdLabelRequest**](CreateAdLabelRequest.md) |  | [required] |

### Return type

[**models::CreateAdLabel201Response**](createAdLabel_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_ad_negative_keyword_list

> models::CreateAdNegativeKeywordList201Response create_ad_negative_keyword_list(create_ad_negative_keyword_list_request, idempotency_key)
Create a negative keyword list

Creates a shared Google Ads negative keyword list, optionally with starting keywords; it is not attached to any campaign yet.  Creates one Google Ads shared negative keyword list with optional initial keywords in a single atomic mutation. Daily quota is reserved for every mutate item, so large batches may return 429 before any change. This operation is not idempotent. The list is not attached to any campaign. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_ad_negative_keyword_list_request** | [**CreateAdNegativeKeywordListRequest**](CreateAdNegativeKeywordListRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::CreateAdNegativeKeywordList201Response**](createAdNegativeKeywordList_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_custom_conversion

> models::CustomConversionResult create_custom_conversion(account_id, create_custom_conversion_request)
Create custom conversion

The first path of `POST /v1/ads/conversions/custom-conversions` (`createAdCustomConversion`), which does the same with `accountId` as a parameter. It keeps working. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Meta ads SocialAccount id. | [required] |
**create_custom_conversion_request** | [**CreateCustomConversionRequest**](CreateCustomConversionRequest.md) |  | [required] |

### Return type

[**models::CustomConversionResult**](CustomConversionResult.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_high_demand_period

> models::CreateHighDemandPeriod201Response create_high_demand_period(create_high_demand_period_request)
Schedule a budget increase

Schedules a temporary budget increase on a Meta campaign or ad set for a busy period, like Black Friday or a launch.  Same target rule as the GET: exactly one of `campaignId` / `adSetId`.  ### Meta constraints  - `timeStart` / `timeEnd` must fall on a 15-minute boundary. - A campaign cannot mix `ABSOLUTE` and `MULTIPLIER` across its schedules. The second type is rejected with \"Can't mix your budget scaling selection\". - Window rules (must sit inside the campaign's run dates, minimum lead time, no overlap) are Meta's, and its message is forwarded verbatim. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_high_demand_period_request** | [**CreateHighDemandPeriodRequest**](CreateHighDemandPeriodRequest.md) |  | [required] |

### Return type

[**models::CreateHighDemandPeriod201Response**](createHighDemandPeriod_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_managed_ad_account_page_portfolio

> models::ConnectManagedAdAccountPage200Response create_managed_ad_account_page_portfolio(platform, managed_ad_account_id, create_managed_ad_account_page_portfolio_request)
Create a business portfolio for the Page

For a Page outside any business portfolio (`nextAction.type: create_business_portfolio`): Zernio creates a portfolio with your own Facebook connection, named after the Page unless `name` says otherwise, adds the Page to it and shares it. Meta keeps the portfolio permanently, so send `consent: true` only after the person agreed to `nextAction.consent`.  - 409 `invalid_resource_state`: the Page is not waiting for a business portfolio, your Facebook connection lacks the `business_management` permission (reconnect it), or you do not have full control of the Page.  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace, and for an account you cannot reach. Needs an owner or billing admin of that workspace with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**platform** | **String** |  | [required] |
**managed_ad_account_id** | **String** | The ad account by Zernio's id. | [required] |
**create_managed_ad_account_page_portfolio_request** | [**CreateManagedAdAccountPagePortfolioRequest**](CreateManagedAdAccountPagePortfolioRequest.md) |  | [required] |

### Return type

[**models::ConnectManagedAdAccountPage200Response**](connectManagedAdAccountPage_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_managed_ads_document_upload

> models::CreateManagedAdsDocumentUpload201Response create_managed_ads_document_upload(create_managed_ads_document_upload_request)
Get an upload link for a verification document

A 15-minute upload link for a document Google's advertiser verification uses, as a PDF, JPEG or PNG of up to 10 MB.  - A business's company registration document, sent with the application. - What Google asks for later (a `googleVerifications` entry is `documents_needed`): the representative's photo ID or a missing registration document.  PUT the file to `uploadUrl` with exactly `contentType`, then send `documentKey` as `registrationDocumentKey` to `POST /v1/ads/managed/enrollment`, or as `representativeIdDocumentKey` or `registrationDocumentKey` to `PATCH /v1/ads/managed/enrollment`. Only Zernio staff can read the file. An upload never attached expires after 7 days.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. Needs an owner or billing admin with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_managed_ads_document_upload_request** | [**CreateManagedAdsDocumentUploadRequest**](CreateManagedAdsDocumentUploadRequest.md) |  | [required] |

### Return type

[**models::CreateManagedAdsDocumentUpload201Response**](createManagedAdsDocumentUpload_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_managed_ads_enrollment

> models::CreateManagedAdsEnrollment201Response create_managed_ads_enrollment(create_managed_ads_enrollment_request)
Apply for ad accounts by Zernio

Applies for ad accounts by Zernio: Meta and Google ad accounts Zernio opens and pays for, funded from your balance. Media spend is passed through at the amount the platforms bill, with no Zernio spend fee.  One application per business: an agency, or a platform for its customers, applies once for each business it advertises for. Each is verified on its own; one Zernio approved opens more ad accounts without applying again.  No email verification code is sent. Businesses can omit `vatId` and go through the same automatic checks. A clean application can be approved and a requested account can open with $5 in the balance.  To add the number later, send `vatId` to `PATCH /v2/ads/managed-businesses/{enrollmentId}` with the same API key. Use `enrollment.id` from this response. This works after approval without reopening review or pausing the account.  If Google requests business verification and we cannot retrieve the registration document without the number, `managed_ads.verification.action_needed` includes the action `upload_documents` and the deadline when Google provides one (usually about 30 days). Provide the tax ID or upload a registration document by then.  In the dashboard, unfunded workspaces add a first top-up or save a card for auto-recharge on the final step (skipped for already-funded owners and internal-billing workspaces).  Unfunded workspaces can still create an enrollment through the API. Its `201` response includes `next_action` with a hosted link for a first top-up. The owner can follow it to fund the balance before approval opens the account.  Ad accounts by Zernio are paid from the usage balance, so the workspace must be on usage-based billing. Send `switchBilling: true` to switch a per-seat workspace in the same request, with the rules and permission of `POST /v1/billing/upgrade-to-metronome`.  - Only `legalName` and `website` are required. - A tax ID with a known country format that is malformed is rejected with HTTP 400, `invalid_field_value`, and `param: vatId`. VIES validity is different: a VIES-invalid or temporarily unverifiable number is returned as an enrollment warning. - When omitted, `entityType`, `country`, `industry`, `contactName`, and `contactEmail` are derived automatically from the VAT ID, website, and workspace. - Consent is implied under the Terms of Service; documents are requested later via PATCH only if Google advertiser verification asks.  ### Errors  - 400 `missing_required_field` on `country`: `country` was omitted and could not be inferred from `vatId`, address, website ccTLD or workspace billing. - 400 `invalid_field_value` on `country`: sanctioned/blocked country (Cuba, Iran, North Korea, Russia). - 400 `invalid_field_value` on `vatId`: malformed tax ID for the resolved country. Fix the format before applying. - 402 `payment_method_required`: `switchBilling` needs a card first. Nothing changed; `details.switch` and `details.pricing` say so. - 409 `invalid_resource_state` (`details.reason: enrollment_exists`, with `details.enrollmentId`): the same business (same tax id, else same legal name and country) already applied or is approved. - 409 `invalid_resource_state` (`details.reason: application_not_approved`, with `details.enrollmentId`): rejected before. In a workspace with an approved business, only re-applying for a rejected business fails here; other businesses apply independently. Re-applications go through support. - 409 `usage_billing_required`: the workspace has a conflicting subscription (for example an active per-seat or Shopify plan) and `switchBilling` was not sent. Workspaces without a conflicting subscription are switched to usage-based billing automatically. `details.action` explains the required next step and `details.pricing` compares the plan with usage-based billing.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. Needs an owner or billing admin with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_managed_ads_enrollment_request** | [**CreateManagedAdsEnrollmentRequest**](CreateManagedAdsEnrollmentRequest.md) |  | [required] |

### Return type

[**models::CreateManagedAdsEnrollment201Response**](createManagedAdsEnrollment_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_value_rule_set

> models::CreateValueRuleSet201Response create_value_rule_set(create_value_rule_set_request)
Create a value rule set

Creates a Meta value rule set that raises or lowers bids for chosen audience segments, ready to attach to ad sets.  Creates a value rule set on the ad account (Meta's `POST /act_X/value_rule_set`). Attach the returned id to an ad set with `valueRuleSetId` on `POST /v1/ads/create` or `PUT /v1/ads/ad-sets/{adSetId}`.  ### Rule order is semantic  Rules are evaluated in array order and only the first matching rule adjusts the bid for an overlapping audience.  ### Adjustment  `adjustValue` is an unsigned magnitude in percent; the direction lives in `adjustSign`. There is no signed field and 0 is out of range.  - `INCREASE` accepts 1-1000. - `DECREASE` accepts 1-90.  ### Criteria  `criteriaValueTypes` is positionally paired with `criteriaValues` (same length, same order). Every type is the literal `\"NONE\"` except on `LOCATION`.  `LOCATION` uses `LOCATION_COUNTRY` / `LOCATION_REGION` / `LOCATION_CITY` / `LOCATION_COMSCORE_MARKET` and may mix them within one criterion. Location values are Targeting-Search keys: a two-letter country code for `LOCATION_COUNTRY`, a numeric key for the rest.  `LOCATION_DMA` was replaced by `LOCATION_COMSCORE_MARKET` on 2026-06-22 and rules using DMAs are no longer active, so this API rejects it.  `AUDIENCE_LABEL` values (e.g. `HIGH_VALUE`) are applied to a Custom Audience in Ads Manager. There is no API to provision them, so label strings are passed through unvalidated and a typo produces a rule that never fires.  ### Read-only in Ads Manager  Ads Manager turns a rule set read-only (this API stays editable) when a rule uses:  - more than 2 criteria - a custom age range - the placements `FB_MARKETPLACE`, `FB_SEARCH`, `FB_VIDEO` or `IG_EXPLORE`  ### Limits  - 6 rule sets per ad account (enforced by Meta, not here) - 10 rules per set - 4 criteria per rule 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_value_rule_set_request** | [**CreateValueRuleSetRequest**](CreateValueRuleSetRequest.md) |  | [required] |

### Return type

[**models::CreateValueRuleSet201Response**](createValueRuleSet_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_zernio_managed_ad_account

> models::OpenedManagedAdAccount create_zernio_managed_ad_account(platform, create_zernio_managed_ad_account_request, idempotency_key)
Open an ad account by Zernio

\"Create an ad account with Zernio\": opens a Meta or Google ad account that Zernio owns and pays for, in the profile, funded from your USD balance. Reuse your `Idempotency-Key` for retries.  For 24 hours after a funding wait, a keyless retry for the same workspace, business, profile, platform and account name returns the same account, even after it opens. Use a new key or a different name to request another account.  Accounts default to `USD`. Workspaces enabled for multi-currency can also open `EUR` or `GBP` accounts (immutable after creation, settled against your USD balance at 0% pass-through using the locked daily ECB reference rate).  Google Ads (`googleads`) is available to every workspace. Meta (`metaads`) is not offered yet and answers 404.  - 201 `state: open`: the account is open. `account.accountId` is the ads account id to use with the other ads endpoints. - 202 `state: requested`: check `waitingFor` for `enrollment` (pending approval), `funding` (add the amount in `message`), `capacity` (queued, nothing needed now) or `provisioning` (being created). Follow the saved account with `GET /v1/ads/budget` until its `state` is `open`.  On Meta, ads run as one of your Facebook Pages shared with Zernio's portfolio: `account.pageConnection` is that step (see `POST /v1/connect/metaads/zernio-managed/{managedAdAccountId}/page`).  A workspace can hold many businesses (an agency, or a platform for its customers): each account opens for one of them (`enrollmentId`), under its legal name, and its ads are checked against its website. A business Zernio approved opens more accounts without applying again.  ### Errors  - 400 `missing_required_field` on `enrollmentId` (`details.reason: enrollment_required`): the workspace has several businesses and neither `enrollmentId` nor an exact `customerLegalName` names one. `details.enrollments` lists them. - 404 on `enrollmentId`: no such business in the workspace. - 409 `invalid_resource_state`: the business's application was rejected. - 404: the profile is not found, or the network is not offered. - 409 `usage_billing_required`: the workspace has a conflicting subscription (for example an active per-seat or Shopify plan); `details.action` explains the required next step. Workspaces without a conflicting subscription are switched automatically. - 402 `workspace_billing_required`: the workspace has no billing account yet and the owner's free tier is already used on another workspace (free-tier workspaces are auto-provisioned).  Answers 404 unless ad accounts by Zernio are enabled for the profile's workspace and the network (`platform`) is offered. Needs an owner or billing admin of the profile's workspace with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**platform** | **String** |  | [required] |
**create_zernio_managed_ad_account_request** | [**CreateZernioManagedAdAccountRequest**](CreateZernioManagedAdAccountRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::OpenedManagedAdAccount**](OpenedManagedAdAccount.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_ad_comment

> models::ReplyToAdComment200Response delete_ad_comment(ad_id, comment_id, since, until)
Delete an ad comment

Delete your own TikTok ad comment or reply. TikTok must return can_delete=true for the comment. Other users' comments can be hidden instead.  Requires Ads access. The ad is resolved within the caller's accessible profiles.  ### Identity resolution  Unknown identity and video item fields are resolved only when needed for this action, then persisted for reuse. Comment-specific fields take precedence.  ### Comment lookup  Before moderation, Zernio verifies that the comment belongs to this ad using TikTok's ad-group comment listing.  - The default search window is the last 30 days. - Use since/until for older comments, with at most 30 days between the dates. - Lookups scan at most 2,000 ad-group comments; narrow the date window if exceeded.  ### Errors  - 404 ad_not_found: TikTok no longer returns the ad needed to resolve identity. Check deletion or archival in TikTok Ads Manager. Listing can still succeed. - 403 feature_not_available: unsupported or unavailable identity. - 403 insufficient_permissions: denied access to ad details. Comes with reconnect guidance and the upstream platformError. - 501 feature_not_available (Meta): with guidance to use the existing inbox comment endpoints and the account/post IDs from GET /v1/ads/{adId}/comments. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** | Internal Zernio ad ID or indexed platform ad ID. | [required] |
**comment_id** | **String** | TikTok comment ID from the ad comment listing. A Meta comment ID (post_comment) answers 501 with the inbox comment endpoints to use. | [required] |
**since** | Option<**String**> | Start date of the comment lookup window, as YYYY-MM-DD or an ISO 8601 date-time with Z or an offset (its UTC date is used). Defaults to 30 days before until. |  |
**until** | Option<**String**> | End date of the comment lookup window, as YYYY-MM-DD or an ISO 8601 date-time with Z or an offset (its UTC date is used). Defaults to today in UTC. |  |

### Return type

[**models::ReplyToAdComment200Response**](replyToAdComment_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_ad_negative_keyword_list

> models::DeleteAdNegativeKeywordList200Response delete_ad_negative_keyword_list(list_id, account_id, stage, idempotency_key, ad_account_id, customer_id, platform)
Delete a negative keyword list

Deletes a shared Google Ads negative keyword list; detach it from every campaign first.  Detach it from all campaigns first; an in-use list is rejected. Only NEGATIVE_KEYWORDS shared sets are supported. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_id** | **String** |  | [required] |
**account_id** | **String** |  | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |
**ad_account_id** | Option<**String**> |  |  |
**customer_id** | Option<**String**> |  |  |
**platform** | Option<**String**> |  |  |

### Return type

[**models::DeleteAdNegativeKeywordList200Response**](deleteAdNegativeKeywordList_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_value_rule_set

> models::DeleteValueRuleSet200Response delete_value_rule_set(value_rule_set_id, account_id, stage)
Delete a value rule set

Deletes a Meta value rule set (detach it from ad sets first, since they are not changed here).  Deletes the rule set (Meta's `POST /{value-rule-set-id}/delete_rule_set`, a custom action edge rather than an HTTP DELETE on its side). Ad sets pointing at it are not modified here; detach them first with `valueRulesApplied: false` on `PUT /v1/ads/ad-sets/{adSetId}`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**value_rule_set_id** | **String** | Platform value rule set id. | [required] |
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |

### Return type

[**models::DeleteValueRuleSet200Response**](deleteValueRuleSet_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## detach_ad_label

> models::DetachAdLabel200Response detach_ad_label(label_id, account_id, stage, ad_account_id, customer_id, campaign_ids, ad_set_ids, ad_ids, keyword_ids)
Detach a Google Ads label

Removes a Google Ads label from the campaigns, ad groups, ads or keywords you name, skipping any that do not have it.  Idempotent; a target without the label is counted in `unchanged`. Fields go in the query string. A JSON body with the same fields is also accepted and, when sent, the query string is ignored. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**label_id** | **String** | Google label id | [required] |
**account_id** | **String** | Zernio Google Ads connection id. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Required when the connection has multiple customers. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |
**campaign_ids** | Option<[**Vec<String>**](String.md)> | Google campaign ids. Repeat the parameter or pass a comma-separated list. |  |
**ad_set_ids** | Option<[**Vec<String>**](String.md)> | Google ad group ids. Repeat the parameter or pass a comma-separated list. |  |
**ad_ids** | Option<[**Vec<String>**](String.md)> | Google ad group ad ids, {adGroupId}~{adId}. Repeat the parameter or pass a comma-separated list. |  |
**keyword_ids** | Option<[**Vec<String>**](String.md)> | Google keyword criterion ids, {adGroupId}~{criterionId}. Repeat the parameter or pass a comma-separated list. |  |

### Return type

[**models::DetachAdLabel200Response**](detachAdLabel_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## dispute_managed_ad_review

> models::DisputeManagedAdReview200Response dispute_managed_ad_review(ad_id, dispute_managed_ad_review_request)
Ask a person to review an ad

\"Ask a person to review\": once per ad that did not pass the Zernio check. Zernio checks it again, usually within 24 hours (`stage: staff_review`, `expectedBy`). Repeating it answers the review as it stands.  ### Errors  - 404 `resource_not_found`: no review of this ad in your workspace. - 409 `invalid_resource_state`: only an ad that did not pass (`status: rejected`) can be reviewed again.  Answers 404 unless ad accounts by Zernio are enabled for your workspace and Zernio's reviewers are on. Needs a full-access key or a signed-in session (a profile-scoped key answers 403), and a role that manages the workspace's billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** | The Zernio ad id. | [required] |
**dispute_managed_ad_review_request** | Option<[**DisputeManagedAdReviewRequest**](DisputeManagedAdReviewRequest.md)> |  |  |

### Return type

[**models::DisputeManagedAdReview200Response**](disputeManagedAdReview_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## edit_ad_negative_keyword_list_keywords

> models::ReplaceAdNegativeKeywordListKeywords200Response edit_ad_negative_keyword_list_keywords(list_id, edit_ad_negative_keyword_list_keywords_request, idempotency_key)
Add or remove negative list keywords

Adds and removes single keywords in a shared Google Ads negative keyword list without resending the full set, affecting every campaign that uses the list.  - `remove` matches by normalized text and match type, and wins over `add` for the same keyword. - Keywords already in the list are not added twice; keywords not in it are skipped on remove. - Creates and removals are applied atomically in one mutation.  ### Quota  Each create or removal consumes one daily operation; the entire batch must fit the remaining quota. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_id** | **String** |  | [required] |
**edit_ad_negative_keyword_list_keywords_request** | [**EditAdNegativeKeywordListKeywordsRequest**](EditAdNegativeKeywordListKeywordsRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::ReplaceAdNegativeKeywordListKeywords200Response**](replaceAdNegativeKeywordListKeywords_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_account_billing

> models::GetAdAccountBilling200Response get_ad_account_billing(account_id, ad_account_id)
Get ad account billing

Reads the payments accounts a Google Ads account can be billed to, plus its billing setups and account budgets.  ### Payments accounts  Payments accounts come from Google's PaymentsAccountService, read as the manager above the customer. They are the monthly invoicing (consolidated billing) accounts of that manager.  An empty `paymentsAccounts` means the manager has no monthly invoicing, so billing cannot be set up through the API and has to be added in Google Ads.  ### Billing setups and budgets  Billing setups and account budgets are read live from Google with their status. Results are cached for 10 minutes and dropped on every setup through Zernio. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Google ads SocialAccount id. | [required] |
**ad_account_id** | Option<**String**> | Google Ads customer id, digits only. Defaults to the connection's selected customer. |  |

### Return type

[**models::GetAdAccountBilling200Response**](getAdAccountBilling_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_account_finance

> models::GetAdAccountFinance200Response get_ad_account_finance(account_id, ad_account_id)
Ad account finances

Shows a Meta ad account's balance, total spend, spend cap and funding source.  Finances of one Meta ad account: prepaid `balance`, lifetime `amountSpent`, account `spendCap` (null = no cap) and the `fundingSource`. Money values are converted from Meta's minor units to whole units of `currency`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**ad_account_id** | **String** | Meta ad account id (act_<n>). | [required] |

### Return type

[**models::GetAdAccountFinance200Response**](getAdAccountFinance_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_account_health

> models::GetAdAccountHealth200Response get_ad_account_health(account_id, ad_account_id)
Check an ad account before creating ads

Checks whether a Meta ad account can run ads right now, with a fix link for each problem.  ### What is checked  - the account status - the payment method - the account spending limit - the Facebook Page and its Instagram account - the Page's Lead Ads terms - the newest pixel event - the WhatsApp number linked to the Page - the last refusal Meta gave a create or boost for a reason only the account owner can fix (`last_refusal`, see below)  Each check reads on its own: one this connection cannot see comes back `unknown` instead of failing the request.  ### Remembered refusals  Meta cannot be asked about a code 31 security check up front. So `last_refusal` reports the last refusal of this kind that a create or boost met:  - a code 31 security check or a temporary block, remembered for the connection (`accountId`) - a payment method, the non-discrimination policy or a disabled account, remembered for the ad account  It stays until a later create succeeds, or for 7 days (1 day for a temporary block).  ### Reading the result  - `ready` is `false` when a create or boost would be refused. `blockers` lists why, each with the `code` a refused create returns (`ad_account_unusable`, `ad_account_payment_required`, `linked_account_required`, `meta_security_check_required`, `ad_account_policy_not_accepted`, ...), a `hint` and a `fix` link. - `status` is `blocked` when any check is `error`, `attention` when one is `warning`, else `ok`. It also counts problems that stop delivery but not a create, such as a reached spending limit, so `status` can be `blocked` while `ready` is `true`. - A check that is not `ok` carries the `code` of the create refusal it explains, when there is one: `lead_terms` (`missing`) carries `lead_ads_terms_not_accepted`, which only lead ads hit. - `missing` marks an optional asset that is not set up (a pixel): only the ads that need it are affected. - `page` describes the Page that `POST /v1/ads/create` uses without `pageId`. When `accountId` is a Facebook or Instagram account with a different Page, its `hint` says so. Without `pageId`, messaging, click-to-WhatsApp and call ads sent with that `accountId` use that account's own Page. - `whatsapp` is `ok` with the number when Meta returns it, else `unknown`: Meta does not share a Page's WhatsApp number with every app, so an empty field is not proof that no number is linked. - An unsettled balance (`account_status` 3) is a `warning`: Meta still accepts creates on it while a payment method is set. - A `fix.url` is either a Meta page or a Zernio dashboard path (starting with `/`).  ### validateOnly  `POST /v1/ads/create` and `POST /v1/ads/boost` with `validateOnly: true` run the account status and payment checks first. A blocked account answers the same `code` with `details.hint` and `details.fix`, without a Meta dry run (Meta counts dry runs as ad writes).  They read the account state cached for up to 5 minutes. This endpoint always reads it fresh and refreshes that cache. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**ad_account_id** | **String** | Meta ad account id (act_<n>). | [required] |

### Return type

[**models::GetAdAccountHealth200Response**](getAdAccountHealth_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_account_hierarchy

> models::GetAdAccountHierarchy200Response get_ad_account_hierarchy(account_id, ad_account_id, customer_id)
Get manager account hierarchy

Shows the Google Ads manager (MCC) and client account tree for a connection, including pending invitations and link status.  ### How the tree is built  It starts from every customer the Google user behind the connection can access directly and walks each tree to any depth with `customer_client`. It then reads each manager's own client links, so every client carries its direct parent, the `managerLinkId` and the link status.  - Invitations a manager sent that the client has not accepted yet appear as clients with `linkStatus: PENDING` (Google returns no name or currency for them). - Refused, canceled and ended links are history and are omitted. - A directly accessible account that is also nested in another tree appears only once, inside that tree.  ### Response fields  - `managerLinks` (on a root): the managers linked to that account, including invitations it can still accept with PATCH /v1/ads/accounts/manager-links. - `directCustomers`: every account the Google user accesses directly (the ones this connection can accept or decline invitations for) with their pending invitations, including accounts that are also nested in a tree. - `unavailable`: customers Google refuses to read (for example a cancelled account), with Google's reason, instead of failing the call. - `truncated`: true when more exist than the limit. Up to 50 roots and 50 managers per root are read. - `cachedAt` and `stale`: the response is cached for 10 minutes per connection.  When the connection is scoped to specific ad accounts, client accounts outside that scope are hidden (managers stay visible). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Google ads SocialAccount id. | [required] |
**ad_account_id** | Option<**String**> | Only return the tree rooted at this customer id (digits only). It must be an account the Google user accesses directly. Omit to list every tree. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for consistency with the other Google Ads account endpoints. |  |

### Return type

[**models::GetAdAccountHierarchy200Response**](getAdAccountHierarchy_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_account_live_entities

> models::GetAdAccountLiveEntities200Response get_ad_account_live_entities(account_id, ad_account_id, status, level, limit, after)
Read an ad account's campaigns and ad sets live

Reads an ad account's campaigns and ad sets straight from Meta, TikTok or Pinterest, so checks like budget limits see current values.  It reads one Meta ad account, TikTok advertiser or Pinterest ad account **live from the platform**, so it is cheap enough to run before every write. For example, a per-ad-account spend ceiling that must see the current daily / lifetime budget rather than the synced copy.  - Meta: a single Graph call per request (the account's `/campaigns` and `/adsets` edges, filtered by `effective_status`). - TikTok: one `campaign/get` and one `adgroup/get` page (TikTok ad groups are returned as `adSets`). - Pinterest: one page of the ad account's `/campaigns` and `/ad_groups` (Pinterest ad groups are returned as `adSets`), plus the ad account for its currency.  Other platforms answer 501 rather than serving synced data.  ### Live vs synced  GET /v1/ads/campaigns and GET /v1/ads/ad-sets serve Zernio's synced store, refreshed by background sync (typically 15 to 60 minutes behind Meta). Their `live=true` re-reads only the on/off switches of at most 20 objects.  This endpoint returns what Meta reports at `readAt`, for every matching campaign and ad set, and stores nothing.  ### Budgets  Budgets and bid amounts are in whole units of `currency`, the same units as the synced rows (Meta's minor units and Pinterest's micro-currency units are converted; TikTok already reports whole units).  A campaign with a campaign budget (Meta Advantage+ campaign budget, TikTok or Pinterest campaign budget optimization) carries `budget`; otherwise each ad set carries its own.  ### Paging  Each level returns at most `limit` rows. When more match, `paging.<level>.after` is a cursor: pass it back as `after` together with `level` to read the next page of that level only.  TikTok pages by number, so a TikTok cursor must be sent with the same `limit` that produced it (another `limit` is a 400).  Pinterest returns at most 250 rows per page, so a `limit` above 250 returns 250 and a cursor for the rest.  ### TikTok specifics  `status` maps to TikTok's `primary_status` filter, which takes one value:  - ACTIVE = delivering (`STATUS_DELIVERY_OK`) - PAUSED = switched off (`STATUS_DISABLE`) - DELETED = `STATUS_DELETE` - omitted = every status except deleted (`STATUS_NOT_DELETE`, which includes enabled entities that are not delivering, such as an ad group in review)  Several values, or IN_PROCESS, WITH_ISSUES, CAMPAIGN_PAUSED and ARCHIVED, are a 400.  Response fields on TikTok:  - `budgetRemaining` and `spendCap` are always null (TikTok reports neither). - Campaign `bidStrategy` is null (TikTok bids per ad group). - Ad set `bidStrategy` is normalized to the Meta vocabulary like GET /v1/ads. - `promotedObject` is `{ pixelId, customEventType, applicationId, customConversionId }` (the keys TikTok has set, as POST /v1/ads/create takes them). - `targeting` holds TikTok's targeting fields verbatim.  ### Pinterest specifics  `status` maps to Pinterest's `entity_statuses` filter: ACTIVE, PAUSED and ARCHIVED, several allowed. Omitted, it reads ACTIVE and PAUSED. IN_PROCESS, WITH_ISSUES, CAMPAIGN_PAUSED and DELETED are a 400.  Response fields on Pinterest:  - `platformCampaignStatus` / `platformAdSetStatus` are Pinterest's `summary_status` (RUNNING, PAUSED, NOT_STARTED, COMPLETED, ADVERTISER_DISABLED, ARCHIVED...); `configuredStatus` is its `status` (ACTIVE, PAUSED, ARCHIVED). - `status` (Zernio) follows `summary_status` when the entity no longer delivers: COMPLETED = completed, ADVERTISER_DISABLED = paused, ARCHIVED = cancelled; otherwise it follows `configuredStatus`. - Campaign `budget` is set only under campaign budget optimization (`daily_spend_cap`, else `lifetime_spend_cap`). Without it, that cap is a spending limit returned as `spendCap`, and each ad set carries its own `budget` (`budget_in_micro_currency` with `budget_type`). - Campaign `schedule` holds the campaign's own start and end dates. - `budgetRemaining`, campaign `bidStrategy` and `promotedObject` are always null. - Ad set `bidStrategy` is `bid_strategy_type` normalized to the Meta vocabulary (AUTOMATIC_BID = LOWEST_COST_WITHOUT_CAP, MAX_BID = LOWEST_COST_WITH_BID_CAP, TARGET_AVG = COST_CAP); `optimizationGoal` is the conversion event the ad group optimizes for; `targeting` is `targeting_spec` verbatim.  ### Errors  A failed platform read is an error, never an empty list: 401 `reconnect_required` when the platform rejects the connection's token, 429 on its rate limit, and `platform_api_error` with the platform's own message and payload otherwise (its 4xx status, or 502). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the platform token. | [required] |
**ad_account_id** | **String** | Meta ad account id (act_<n>), TikTok advertiser id (digits) or Pinterest ad account id (digits). | [required] |
**status** | Option<**String**> | Comma-separated Meta `effective_status` values to keep: ACTIVE, PAUSED, IN_PROCESS, WITH_ISSUES, DELETED, ARCHIVED, and CAMPAIGN_PAUSED (ad sets only; the campaigns level ignores it). Defaults to every status except DELETED and ARCHIVED. An unknown value is a 400.  TikTok takes a single value: ACTIVE, PAUSED or DELETED. Pinterest takes ACTIVE, PAUSED and ARCHIVED (see the description). |  |
**level** | Option<**String**> | Read only one level. Required with `after`. Both levels are read when omitted. |  |
**limit** | Option<**i32**> | Maximum rows per level in this response. |  |[default to 200]
**after** | Option<**String**> | Cursor from `paging.campaigns.after` or `paging.adSets.after` of a previous response. Requires `level` (and on TikTok the same `limit`). |  |

### Return type

[**models::GetAdAccountLiveEntities200Response**](getAdAccountLiveEntities_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_budget

> models::GetAdBudget200Response get_ad_budget(enrollment_id, account_id, profile_id, status, limit, cursor)
Get the ad budget of ad accounts by Zernio

Your balance seen from ads: what ad accounts by Zernio spent today and this month, the Zernio fee, the days of spend the balance still covers, and each account with where it stands.  This is how to follow an account you opened with `POST /v1/connect/{platform}/zernio-managed`: poll it until the account's `state` is `open` (its `accountId` is then set), reading `waitingFor` and `message` while it is `requested`.  `accounts` lists only accounts in profiles you can see; the totals are the workspace's. A workspace with no billing set up yet answers `state: not_enrolled` with no accounts.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. Needs a full-access key or a signed-in session (a profile-scoped key answers 403), and the workspace's owner, an admin or a billing admin. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**enrollment_id** | Option<**String**> | Only accounts belonging to this business (enrollmentId). |  |
**account_id** | Option<**String**> | Only this account (matches managedAdAccountId or the connected ads accountId). |  |
**profile_id** | Option<**String**> | Only accounts in this profile. |  |
**status** | Option<[**ManagedAdAccountStatus**](ManagedAdAccountStatus.md)> | Only accounts with this lifecycle status. |  |
**limit** | Option<**i32**> |  |  |[default to 50]
**cursor** | Option<**String**> | Opaque cursor from the previous response's pagination.nextCursor. |  |

### Return type

[**models::GetAdBudget200Response**](getAdBudget_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_comments

> models::GetAdComments200Response get_ad_comments(ad_id, placement, limit, since, until, cursor)
List comments on an ad

Lists the comments on an ad's post, including dark posts that never ran organically, so you can moderate ad engagement.  Useful for moderating or analyzing engagement on dark posts (ad creatives that never went live organically). The regular GET /v1/inbox/comments/{postId} endpoint cannot serve these because dark posts are not in Zernio's post database.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. Response shape matches GET /v1/inbox/comments/{postId}.  ### Ad identifiers  The `{adId}` path segment accepts any identifier dialect Zernio indexes for the ad, so the caller doesn't need a translation step:  - Zernio internal `_id` (24-char hex) - The numeric `platformAdId` (the value shipped in `comment.received` webhooks as `comment.ad.id`) - The creative's `effective_object_story_id` / `effective_instagram_media_id`  ### Meta (Facebook and Instagram)  An ad that runs on both Facebook feed and Instagram feed has two separate underlying posts with separate comment threads (the creative's effective_object_story_id and effective_instagram_media_id).  Use the `placement` query param to pick one. With no param the Instagram side is returned when it exists, otherwise Facebook. The identifiers are read from the ad record (persisted during sync) with a Marketing-API fallback for ads that predate the field.  #### Placement variants  Comments can land on extra posts Meta creates for placement variants, which the creative does not report. These are read too, merged newest first:  - Instagram: every media a `comment.received` for this ad arrived on. - Facebook: every dark post matched to this ad by its copy.  With more than one post, `pagination.cursor` is a Zernio cursor covering all of them: pass it back unchanged.  #### Instagram account requirement  For Instagram-placed comments, the Instagram account that runs the ad must be connected to Zernio, because those comments are read through that account's token.  If no connected Instagram account on the profile can read the ad's media, the call returns ads_connection_required. The Facebook side, if any, is still readable via ?placement=facebook.  ### TikTok  TikTok uses the connected TikTok Ads advertiser token and supports both paid video ads and Spark Ads. `placement` is Meta-only and returns a 400 for TikTok.  #### Date window and pagination  `since` and `until` select a date window of at most 30 days; the default is the last 30 days.  TikTok searches by ad group, so Zernio filters each page to this ad. A page can be empty while `pagination.hasMore` is true. Reuse `pagination.cursor` with the same `limit`; the cursor retains the date window.  For Smart+ ads TikTok does not report which ad a comment came from, so Zernio matches by the ad's video item. A Smart+ ad without a video item ID returns every Smart+ comment of its ad group.  #### Lookups  Listing needs no identity or video item ID. `meta.tiktokItemId: null` does not prevent listing.  When the ad group is stored, each page makes one comment-list call and no ad-detail lookup, including for external ads that TikTok no longer returns from ad details. If the ad group is missing, Zernio fetches ad details:  - 404 ad_not_found: details are unavailable - 400 ad_not_commentable: no ad group  #### Replies and moderation flags  TikTok returns replies as separate comments with `parentId`; nested reply fetching is not supported.  - `canReply`: requires a first-level comment, comment-management permission, a video item ID and a supported TT_USER or CUSTOMIZED_USER identity. - `canDelete`: requires TikTok's own-comment deletion capability, a video item ID and a supported identity. - `canHide`: true, because visibility changes need only advertiser and comment IDs. - `canLike`: false.  `canReply` and `canDelete` are both false when identity or item is unknown. Listing uses stored and comment-specific fields without fetching identity. A direct reply or delete request can lazily resolve missing fields and succeed even after a false flag.  Use the ad comment reply, hide and delete operations below to moderate TikTok comments.  ### LinkedIn  Comments are read from the post the ad promotes (the creative's post URN, stored during sync), through a connected LinkedIn account: the Company Page behind any of your team's ads connections to the ad account first, then a connected personal profile.  Each comment's `from` carries the commenter's `name`, `headline` and `profileUrl`.  - 400 `ad_not_commentable`: LinkedIn did not return the ad's post (common on paused or older ads). - 422 `linked_account_required`: no connected LinkedIn account stands behind the ads connection. - 403 `ad_not_commentable`: no connected account can read the post. A Company Page reads its own posts only, so a Thought Leader ad (a post written by a person) needs that person's LinkedIn profile connected.  `meta.postUrn` and `meta.linkedinAccountId` can be passed to /v1/inbox/comments/{postId} to reply or delete. `placement`, `since` and `until` do not apply.  ### Other platforms  Other platforms return feature_not_available. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** | Internal Zernio ad ID or indexed platform ad/post ID. | [required] |
**placement** | Option<**String**> | Which side of the ad to return comments for. Omit to default to the Instagram side when present, else Facebook. Returns ad_not_commentable if the ad has no such placement. |  |
**limit** | Option<**i32**> |  |  |[default to 25]
**since** | Option<**String**> | TikTok-only start date, as YYYY-MM-DD or an ISO 8601 date-time with Z or an offset (its UTC date is used). Defaults to 30 days before until. Maximum window is 30 days. Other ads ignore it. |  |
**until** | Option<**String**> | TikTok-only end date, as YYYY-MM-DD or an ISO 8601 date-time with Z or an offset (its UTC date is used). Defaults to today in UTC. Other ads ignore it. |  |
**cursor** | Option<**String**> | Pagination cursor from a previous response. |  |

### Return type

[**models::GetAdComments200Response**](getAdComments_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_negative_keyword_list

> models::GetAdNegativeKeywordList200Response get_ad_negative_keyword_list(list_id, account_id, ad_account_id, customer_id, platform)
Get a negative keyword list

Shows one shared Google Ads negative keyword list with all of its keywords.  Google Ads shared negative keyword lists (shared_set type NEGATIVE_KEYWORDS). Reads are cached for 10 minutes; quota exhaustion may return the last successful result for up to 7 days with stale=true. Customer selection is limited to this connection and its account scope. Includes the keywords and their criterion ids. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_id** | **String** |  | [required] |
**account_id** | **String** |  | [required] |
**ad_account_id** | Option<**String**> |  |  |
**customer_id** | Option<**String**> |  |  |
**platform** | Option<**String**> |  |  |

### Return type

[**models::GetAdNegativeKeywordList200Response**](getAdNegativeKeywordList_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_spend_statement

> models::GetAdSpendStatement200Response get_ad_spend_statement(from, to, currency, enrollment_id, account_id, limit, cursor)
Get the ad spend statement

What ad accounts by Zernio charged to your balance over `[from, to)`, media spend and the Zernio fee itemized apart, per account and per day.  Non-USD accounts (`EUR`, `GBP`) settle against your USD balance at 0% pass-through using the daily European Central Bank (ECB) reference rate locked on each day's first charge, and include `accountCurrency`, `nativeSpendCents`, `fxRate`, and `fxRateDate`.  A day is `final` once the networks' late reporting is in; until then a true-up may still adjust it. Not a tax invoice: VAT was invoiced on the top-ups that funded the balance.  With `currency: usd`, `owedCents` and `owedExplanation` say what the balance owes now.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. Needs usage-based billing (403 `feature_not_available` otherwise), and a full-access key or a signed-in session (a profile-scoped key answers 403) of the workspace's owner, an admin or a billing admin. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**from** | **String** | Start, included (ISO 8601). | [required] |
**to** | **String** | End, excluded (ISO 8601). After `from`. | [required] |
**currency** | Option<**String**> |  |  |[default to usd]
**enrollment_id** | Option<**String**> | Only charges for accounts belonging to this business (enrollmentId). |  |
**account_id** | Option<**String**> | Only charges for this account (matches managedAdAccountId or the connected ads accountId). |  |
**limit** | Option<**i32**> |  |  |[default to 50]
**cursor** | Option<**String**> | Opaque cursor from the previous response's pagination.nextCursor. |  |

### Return type

[**models::GetAdSpendStatement200Response**](getAdSpendStatement_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ads_activity_log

> models::GetAdsActivityLog200Response get_ads_activity_log(account_id, ad_account_id, since, until, object_id, limit, after)
Ad account change / audit log

Shows who changed what in an ad account and when, as an audit log of edits to campaigns, ad sets and ads.  ### Google  Reads the customer's `change_event` history, newest first. `adAccountId` is the numeric customer id.  Google keeps 30 days of it, counted to the hour, so `since` defaults to 28 days ago on the account's clock, the oldest whole day always inside them, and an older `since` returns 400. `until` defaults to today.  Each change is mapped onto the Meta row shape:  - `event_type` = resource_change_operation (CREATE, UPDATE, REMOVE) - `event_time` = change_date_time - `actor_name` = user_email - `object_type` = change_resource_type - `object_id` = the last numeric id of `object_resource_name` - `application_name` = client_type - `changed_fields` (array) - `extra_data` = a JSON string `{ old, new }` with Google's old and new resource  #### Pagination  Pass `paging.after` back as `after` for the next page; it is null when nothing older is left.  A page never splits a change batch (the changes of one request share an `event_time`). So a page can hold fewer rows than `limit` while more follow, or more when one batch is larger than `limit`.  ### Meta  Account-level audit log from Meta's `/act_X/activities`: who changed what and when (creates, edits, status flips, budget changes...). Includes Meta's translated event names and the structured before/after in `extra_data`. Rows are returned verbatim.  Meta has no server-side per-object filter on this edge, so `objectId` filters the returned page client-side. Combine it with paging to walk history for one campaign/ad set/ad. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**ad_account_id** | **String** | Meta ad account id (act_<n>), or the Google customer id (digits only). | [required] |
**since** | Option<**String**> | Start of range (YYYY-MM-DD). Google: at most 28 days ago, the default. |  |
**until** | Option<**String**> | End of range (YYYY-MM-DD). |  |
**object_id** | Option<**String**> | Client-side filter to one object id (campaign, ad set / ad group or ad). |  |
**limit** | Option<**i32**> | Rows per page |  |[default to 50]
**after** | Option<**String**> | Cursor from paging.after of the previous page. |  |

### Return type

[**models::GetAdsActivityLog200Response**](getAdsActivityLog_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_dsa_defaults

> models::GetDsaDefaults200Response get_dsa_defaults(account_id, ad_account_id)
Get ad account DSA defaults

Shows the default EU DSA beneficiary and payor set on a Meta ad account.  Returns the default DSA beneficiary and payor currently set on a Meta ad account, whether they were set via `PATCH /v1/ads/accounts` or in Meta Ads Manager. Fields are omitted when no default is configured. Meta accounts only. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Account ID (metaads, or a facebook/instagram posting account) | [required] |
**ad_account_id** | **String** | Meta ad account ID (act_...) | [required] |

### Return type

[**models::GetDsaDefaults200Response**](getDsaDefaults_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_dsa_recommendations

> models::GetDsaRecommendations200Response get_dsa_recommendations(account_id, ad_account_id)
Get DSA recommendations

Suggests beneficiary and payor names for a Meta ad account's EU DSA disclosures, for your user to pick from.  Returns Meta's suggested beneficiary/payor names for an ad account, derived by Meta from the account's recent activity. Useful for prefilling `dsaBeneficiary`/`dsaPayor` inputs, or the defaults sent to `PATCH /v1/ads/accounts`, in your own UI.  Meta returns a single flat list. Entries are not labeled as beneficiary or payor, and since these are legal disclosures Zernio never applies them automatically: let your user pick the right entity. The list may be empty for accounts with little activity. Meta accounts only. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Account ID (metaads, or a facebook/instagram posting account) | [required] |
**ad_account_id** | **String** | Meta ad account ID (act_...) | [required] |

### Return type

[**models::GetDsaRecommendations200Response**](getDsaRecommendations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ios_fourteen_campaign_limits

> models::GetIosFourteenCampaignLimits200Response get_ios_fourteen_campaign_limits(account_id, ad_account_id, application_id)
Get iOS 14 campaign limits

Shows Meta's iOS 14 campaign limits for an app on an ad account (it does not confirm the app is set up for iOS promotion).  applicationId is sent as Meta app_id. This read does not establish that the application is configured for iOS promotion. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio Meta Ads or Facebook SocialAccount ID. | [required] |
**ad_account_id** | **String** | Meta ad account ID including the act_ prefix. | [required] |
**application_id** | **String** | Meta application ID from advertisable-applications. | [required] |

### Return type

[**models::GetIosFourteenCampaignLimits200Response**](getIosFourteenCampaignLimits_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_managed_ad_account_page

> models::GetManagedAdAccountPage200Response get_managed_ad_account_page(platform, managed_ad_account_id)
Get the Page step of a Meta ad account by Zernio

The Facebook Page step of a Meta ad account by Zernio: where it stands (`pageConnection`), the Pages connected in the profile it may run as (`candidates`), and the one Zernio would pick (`suggestedPageId`).  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace, and for an account you cannot reach. Needs an owner or billing admin of that workspace with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**platform** | **String** |  | [required] |
**managed_ad_account_id** | **String** | The ad account by Zernio's id (`account.id` of the open call). | [required] |

### Return type

[**models::GetManagedAdAccountPage200Response**](getManagedAdAccountPage_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_managed_ads_capabilities

> models::GetManagedAdsCapabilities200Response get_managed_ads_capabilities()
What ad accounts by Zernio cannot run

What an ad account by Zernio refuses before anything is sent, so an ad builder can grey it out.  It covers the special ad categories that need the advertiser's own verification (credit, financial products, gambling, social issues, elections, politics), targeting Singapore or Taiwan (or a region that includes them, such as Asia), reservation buying, and Merchant Center through your own account. Each comes with the sentence to show.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. 

### Parameters

This endpoint does not need any parameter.

### Return type

[**models::GetManagedAdsCapabilities200Response**](getManagedAdsCapabilities_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_managed_ads_enrollment

> models::GetManagedAdsEnrollment200Response get_managed_ads_enrollment(enrollment_id, account_id, profile_id, status, limit, cursor)
Get the application for ad accounts by Zernio

The workspace's application for ad accounts by Zernio (Zernio-managed ad accounts, paid from your balance), what Google's advertiser verification still asks for on its Google accounts, and the billing address to suggest as the registered address.  - `enrollment`: the workspace's main business (the latest approved, else the one in review, else the latest). Null until the workspace applies (`POST /v1/ads/managed/enrollment`). - `enrollments`: every business of the workspace, newest first. - `googleVerifications`: one entry per Google ad account by Zernio. `display: documents_needed` lists the documents to upload (`needs`) before `deadline`; upload them with `POST /v1/ads/managed/enrollment/document`, then attach them with `PATCH /v1/ads/managed/enrollment`. `display: verify_with_google`: once Zernio shares Google's verification link (usually for an individual), verify at `link` before `deadline`. - `googleVerifications[].missingDetails`: what the application still lacks for Google to verify the business. Send it with `PATCH /v1/ads/managed/enrollment`.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. Needs a full-access key or a signed-in session (a profile-scoped key answers 403), and the workspace's owner, an admin or a billing admin. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**enrollment_id** | Option<**String**> | Only this business (enrollmentId). |  |
**account_id** | Option<**String**> | Only the business owning this account (matches managedAdAccountId or the connected ads accountId). |  |
**profile_id** | Option<**String**> | Only businesses linked to this profile. |  |
**status** | Option<**String**> | Only businesses with this application status. |  |
**limit** | Option<**i32**> |  |  |[default to 50]
**cursor** | Option<**String**> | Opaque cursor from the previous response's pagination.nextCursor. |  |

### Return type

[**models::GetManagedAdsEnrollment200Response**](getManagedAdsEnrollment_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_managed_app_authorization

> models::GetManagedAppAuthorization200Response get_managed_app_authorization(account_id, app_id)
Check a Meta app's authorization of an ad account by Zernio

Whether your Meta app lists this ad account by Zernio under \"Authorized ad account IDs\", which Meta requires before the app's ads can run from it.  When `ready` is false, `steps` and `settingsUrl` say how to add it: only an admin of the app can, in Meta for Developers (Meta has no API for it). A yes is kept for 10 minutes.  ### Errors  - 400 `invalid_field_value` on `accountId`: not an ad account by Zernio. Your own ad accounts are authorized in your app as usual. - 503 `temporarily_unavailable`: Meta did not answer. Try again in a minute.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ads account id of the Meta ad account by Zernio. | [required] |
**app_id** | **String** | The numeric Meta app id. | [required] |

### Return type

[**models::GetManagedAppAuthorization200Response**](getManagedAppAuthorization_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_managed_merchant_center

> models::GetManagedMerchantCenter200Response get_managed_merchant_center(platform, managed_ad_account_id)
Get the Merchant Center of a Google ad account by Zernio

The Merchant Center Zernio set up for a Google ad account by Zernio: what is left to do (verify the website) and where its products come from. `merchantCenter` is null until it is started.  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace, and for an account you cannot reach. Needs an owner or billing admin of that workspace with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**platform** | **String** |  | [required] |
**managed_ad_account_id** | **String** | The ad account by Zernio's id. | [required] |

### Return type

[**models::GetManagedMerchantCenter200Response**](getManagedMerchantCenter_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_value_rule_set

> models::GetValueRuleSet200Response get_value_rule_set(value_rule_set_id, account_id)
Read a value rule set

Shows one Meta value rule set with all its rules and criteria, the first step before editing it.  Reads one value rule set including every nested rule id and criterion id. This is step one of any edit: `PUT` is a full replace, so you need the ids before you can keep the objects you are not changing.  Meta's own read returns `GENDER` values lowercase (`\"male\"`) while writes require `\"MALE\"`. Values are passed through untouched, so never case-compare a stored rule against a fetched one.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**value_rule_set_id** | **String** | Platform value rule set id. | [required] |
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |

### Return type

[**models::GetValueRuleSet200Response**](getValueRuleSet_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## hide_ad_comment

> models::HideAdComment200Response hide_ad_comment(ad_id, comment_id, hide_ad_comment_request, since, until)
Hide or unhide an ad comment

Hide or restore a TikTok ad comment. Send hidden=true to hide it or hidden=false to make it public again.  Identity and video item ID are not required; no identity lookup is performed.  Requires Ads access. The ad is resolved within the caller's accessible profiles.  ### Comment lookup  Before moderation, Zernio verifies that the comment belongs to this ad using TikTok's ad-group comment listing.  - The default search window is the last 30 days. - Use since/until for older comments, with at most 30 days between the dates. - Lookups scan at most 2,000 ad-group comments; narrow the date window if exceeded.  ### Meta  Meta returns 501 feature_not_available with guidance to use the existing inbox comment endpoints and the account/post IDs from GET /v1/ads/{adId}/comments. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** | Internal Zernio ad ID or indexed platform ad ID. | [required] |
**comment_id** | **String** | TikTok comment ID from the ad comment listing. A Meta comment ID (post_comment) answers 501 with the inbox comment endpoints to use. | [required] |
**hide_ad_comment_request** | [**HideAdCommentRequest**](HideAdCommentRequest.md) |  | [required] |
**since** | Option<**String**> | Start date of the comment lookup window, as YYYY-MM-DD or an ISO 8601 date-time with Z or an offset (its UTC date is used). Defaults to 30 days before until. |  |
**until** | Option<**String**> | End date of the comment lookup window, as YYYY-MM-DD or an ISO 8601 date-time with Z or an offset (its UTC date is used). Defaults to today in UTC. |  |

### Return type

[**models::HideAdComment200Response**](hideAdComment_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## invite_ad_account_to_manager

> models::GoogleAdsManagerLink invite_ad_account_to_manager(invite_ad_account_to_manager_request)
Invite a client account to a manager

Invites a Google Ads account to be managed by one of your manager accounts; the link stays pending until the client accepts.  Sends a manager-to-client link invitation from `managerCustomerId` to `clientCustomerId` (Google's CustomerClientLinkService).  - The manager must be one the connection's Google user reaches, directly or under another manager (see GET /v1/ads/accounts/hierarchy). - The client can be any Google Ads account.  The link stays `PENDING` until someone with access to the client accepts it in Google Ads or through PATCH on this path.  Not idempotent: Google refuses a second invitation while one is pending. Send `validateOnly: true` to have Google check the request without sending anything. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**invite_ad_account_to_manager_request** | [**InviteAdAccountToManagerRequest**](InviteAdAccountToManagerRequest.md) |  | [required] |

### Return type

[**models::GoogleAdsManagerLink**](GoogleAdsManagerLink.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## invite_ad_account_user

> models::GoogleAdsUserAccessInvitationResult invite_ad_account_user(invite_ad_account_user_request)
Invite a user to an ad account by email

Emails someone an invitation to a Google Ads account with the access role you choose, for example to hand a client account you created under your manager to its owner.  It creates a user access invitation (Google's CustomerUserAccessInvitationService) on `adAccountId`. The recipient accepts from the email, possibly with another Google account.  ### Access needed  The connection's Google user needs admin access to that account, directly or through a manager above it. That is the case for an account created with POST /v1/ads/accounts.  ### Multi-party approval  When Google requires multi-party approval, nothing is sent until a second admin of the account approves the request in Google Ads.  The response then has `status: PENDING_APPROVAL` and a `multiPartyAuthReviewId` instead of an `invitationId`. DELETE /v1/ads/accounts/user-invitations/pending-approvals withdraws it.  ### Retries and validation  Not idempotent: Google refuses a second invitation while the email has one pending or awaiting approval.  Google has no server-side check for this call. So `validateOnly: true` reads the account's invitations with the same credentials (proving the account is reachable) and fails if the email already has a pending one, without sending anything. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**invite_ad_account_user_request** | [**InviteAdAccountUserRequest**](InviteAdAccountUserRequest.md) |  | [required] |

### Return type

[**models::GoogleAdsUserAccessInvitationResult**](GoogleAdsUserAccessInvitationResult.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## keep_managed_ad_account

> models::SetManagedAdAccountMonthlyCap200Response keep_managed_ad_account(account_id)
Keep an unused ad account by Zernio

\"Keep this account\": stops Zernio closing an ad account by Zernio that had no campaigns and no spend, after it warned (`closesUnusedAt`, `canKeep`). Works once per account.  ### Errors  - 400 `invalid_field_value` on `accountId`: not an ad account by Zernio. - 409 `invalid_resource_state`: the account was not warned, was kept before, or is closing.  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ads account id of the ad account by Zernio. | [required] |

### Return type

[**models::SetManagedAdAccountMonthlyCap200Response**](setManagedAdAccountMonthlyCap_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_account_call_assets

> models::ListAccountCallAssets200Response list_account_call_assets(account_id, ad_account_id, customer_id)
List account call assets

Lists the call assets (phone numbers) attached at account level in Google Ads, which can show on ads across all campaigns.  Fresh reads are cached for 10 minutes; exhausted quota may return the last successful read with stale=true. Inherited assets are not included. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**ad_account_id** | Option<**String**> |  |  |
**customer_id** | Option<**String**> |  |  |

### Return type

[**models::ListAccountCallAssets200Response**](listAccountCallAssets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_account_callouts

> models::ListAccountCallouts200Response list_account_callouts(account_id, ad_account_id, customer_id)
List account callouts

Lists the callouts attached at account level in Google Ads, which can show on ads across all campaigns.  Fresh reads are cached for 10 minutes; exhausted quota may return the last successful read with stale=true. Inherited assets are not included. Preserves Google RMF C.75 account-level callouts. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**ad_account_id** | Option<**String**> |  |  |
**customer_id** | Option<**String**> |  |  |

### Return type

[**models::ListAccountCallouts200Response**](listAccountCallouts_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_account_sitelinks

> models::ListAccountSitelinks200Response list_account_sitelinks(account_id, ad_account_id, customer_id)
List account sitelinks

Lists the sitelinks attached at account level in Google Ads, which can show on ads across all campaigns.  Fresh reads are cached for 10 minutes; exhausted quota may return the last successful read with stale=true. Inherited assets are not included. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**ad_account_id** | Option<**String**> |  |  |
**customer_id** | Option<**String**> |  |  |

### Return type

[**models::ListAccountSitelinks200Response**](listAccountSitelinks_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_account_structured_snippets

> models::ListAccountStructuredSnippets200Response list_account_structured_snippets(account_id, ad_account_id, customer_id)
List account snippets

Lists the structured snippets attached at account level in Google Ads, which can show on ads across all campaigns.  Fresh reads are cached for 10 minutes; exhausted quota may return the last successful read with stale=true. Inherited assets are not included. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**ad_account_id** | Option<**String**> |  |  |
**customer_id** | Option<**String**> |  |  |

### Return type

[**models::ListAccountStructuredSnippets200Response**](listAccountStructuredSnippets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_account_user_invitation_approvals

> models::ListAdAccountUserInvitationApprovals200Response list_ad_account_user_invitation_approvals(account_id, ad_account_id)
List invitations awaiting multi-party approval

Lists the email invitations to a Google Ads account that Google is holding until a second admin approves them.  When Google requires multi-party approval, POST /v1/ads/accounts/user-invitations answers `status: PENDING_APPROVAL` and sends nothing. Those requests are not in GET /v1/ads/accounts/user-invitations.  This reads Google's `multi_party_auth_review` resource for the ones still `PENDING` that target an invitation. Approved, rejected, revoked and expired reviews are not listed.  ### Caching  Results are cached for 10 minutes and dropped on every invite or withdrawal through Zernio. An approval or rejection made in Google Ads can take that long to show. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Google ads SocialAccount id. | [required] |
**ad_account_id** | Option<**String**> | Google Ads customer id, digits only. Defaults to the connection's selected customer. |  |

### Return type

[**models::ListAdAccountUserInvitationApprovals200Response**](listAdAccountUserInvitationApprovals_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_account_user_invitations

> models::ListAdAccountUserInvitations200Response list_ad_account_user_invitations(account_id, ad_account_id)
List user access invitations

Lists the email invitations to a Google Ads account, with their role and status.  Reads Google's `customer_user_access_invitation` resource for one customer. Listed invitations are:  - `PENDING` - `DECLINED` - `EXPIRED` (Google expires them 20 days after sending)  ### Not listed  - An accepted invitation becomes a user of the account and leaves this list, which can take Google up to 24 hours. - An invitation still waiting for multi-party approval is not listed until a second admin approves it. GET /v1/ads/accounts/user-invitations/pending-approvals lists those.  Results are cached for 10 minutes and dropped on every invite or revoke through Zernio. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Google ads SocialAccount id. | [required] |
**ad_account_id** | Option<**String**> | Google Ads customer id, digits only. Defaults to the connection's selected customer. |  |

### Return type

[**models::ListAdAccountUserInvitations200Response**](listAdAccountUserInvitations_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_account_users

> models::ListAdAccountUsers200Response list_ad_account_users(account_id, ad_account_id, business_id)
Ad account users

Lists the people in a business portfolio assigned to a Meta ad account, with what each can do.  Ids are business-scoped user ids (see `GET /v1/ads/businesses/users`). 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**ad_account_id** | **String** | Meta ad account id (act_<n>). | [required] |
**business_id** | **String** | Business portfolio whose people to list. | [required] |

### Return type

[**models::ListAdAccountUsers200Response**](listAdAccountUsers_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_accounts

> models::ListAdAccounts200Response list_ad_accounts(account_id, ad_account_id, limit, in_scope_only, live)
List ad accounts

Lists the ad accounts a connection can manage, such as Meta ad accounts, TikTok advertisers or Google Ads customers.  `accountId` is the id of one connection. A `profileId` is not accepted: `GET /v1/accounts?category=ads&profileId=...` lists the ads connections of a profile, and `_id` is the value to pass.  Returns the platform ad accounts available for the given account (e.g. Meta ad accounts, TikTok advertiser IDs, Google Ads customer IDs).  ### Meta  Meta business-login accounts use their own system-user token.  Fresh Meta discovery includes businessId and businessName from the owning Business Manager when available. Cached entries gain these fields after the next discovery refresh.  ### TikTok agencies  1. Zernio enumerates every advertiser under every Business Center the token can read (paginated server-side). 2. It then chunks the lookup against TikTok's `/advertiser/info/` endpoint (which has a per-call cap of ≤100 IDs).  Solo advertisers without a BC fall back to the OAuth-time `advertiser_ids` list. The result is cached for 1h on the SocialAccount and lazy-refreshed on first call after expiry.  ### Google Ads  Responds `429` when Google's API quota is temporarily exhausted (instead of an empty list). Retry after a delay.  ### Reddit Ads (`redditads`)  Every Reddit ad account the connected Reddit user can reach, with `businessId`, `approvalStatus` (Reddit's `admin_approval`), `timezone` and `type`.  ### Selection (`selected`)  Every listed ad account carries `selected`: whether it is in the connection's ad-account selection. That is the ad accounts picked at connect time or in the dashboard picker, the ones Zernio syncs. On a connection without a selection every ad account is `selected: true`.  Writes through /v1/ads endpoints to an ad account with `selected: false` answer `403 ad_account_not_selected`. Add it to the selection first (dashboard picker, or `GET /v1/connect/{platform}/ads` with `adAccountIds`).  The list includes unselected ad accounts by default, except on a Meta or TikTok connection with a selection, which lists them only with `live=true`. Pass `inScopeOnly=true` to get only the ones this connection can use.  ### Ad accounts by Zernio  A connection opened with `POST /v1/connect/{platform}/zernio-managed` lists exactly one ad account, its own, with `managedByZernio: true`. `live`, `inScopeOnly` and `limit` do not change that. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Id of the connection (`_id` in `GET /v1/accounts`) | [required] |
**ad_account_id** | Option<**String**> | Filter response to a single platform ad account ID (e.g. `act_123` for Meta, advertiser_id for TikTok). Returns at most one item. |  |
**limit** | Option<**i32**> | Clamp the returned `accounts[]` length. Useful for typeahead pickers on agency tokens with hundreds of advertisers. |  |
**in_scope_only** | Option<**bool**> | `true` returns only the ad accounts this connection accepts as `adAccountId` on the other /v1/ads endpoints, i.e. those inside its ad-account selection (every item then has `selected: true`).  Without it, every ad account the login can reach is listed and `selected` flags selection membership. Exception: a Meta or TikTok connection with a selection lists unselected ad accounts only with `live=true`.  - Meta, LinkedIn, X, Reddit and TikTok: drops the ad accounts with `selected: false`; a connection without a selection keeps them all. - Google Ads: also drops customers the login reaches that are not on this connection (for example ones selected on another connection of the same login), which those endpoints answer with a 400. - Pinterest: no selection, so the list is unchanged. |  |[default to false]
**live** | Option<**bool**> | `true` lists the ad accounts the login reaches live from the platform instead of the stored catalog.  A Meta or TikTok connection with an ad-account selection stores only its selected ad accounts, so without `live=true` it lists only those (a stale catalog falls back to a live listing). With it, every reachable ad account is listed, the others with `selected: false`. |  |[default to false]

### Return type

[**models::ListAdAccounts200Response**](listAdAccounts_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_labels

> models::ListAdLabels200Response list_ad_labels(account_id, ad_account_id, customer_id, limit, after)
List ad labels

Lists the labels used to organise campaigns and ads in an ad account.  ### Meta  Pass `adAccountId=act_<n>`. Rows are Meta's `/act_X/adlabels` returned verbatim (id, name, created/updated time), paginated with `limit` / `after`.  ### Google Ads  Pass the numeric customer id as `adAccountId` (optional when the connection has a single customer).  - Returns every non-removed label as a `GoogleAdLabel` in one page (`paging.after` is always null). - Reads are cached for 10 minutes. - When the shared Google quota is exhausted, the last successful result is served with `stale: true`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id. For Meta, the posting or ads variant used to resolve the token. | [required] |
**ad_account_id** | Option<**String**> | Meta ad account id (act_<n>), or the Google Ads customer id (digits only). |  |
**customer_id** | Option<**String**> | Google only. Alias of adAccountId, kept for existing callers. |  |
**limit** | Option<**i32**> | Meta only. Rows per page. |  |[default to 25]
**after** | Option<**String**> | Meta only. Cursor from paging.after of the previous page. |  |

### Return type

[**models::ListAdLabels200Response**](listAdLabels_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_negative_keyword_lists

> models::ListAdNegativeKeywordLists200Response list_ad_negative_keyword_lists(account_id, ad_account_id, customer_id, platform)
List negative keyword lists

Lists the shared negative keyword lists in a Google Ads account, which you can apply to many campaigns at once.  Google Ads shared negative keyword lists (shared_set type NEGATIVE_KEYWORDS). Reads are cached for 10 minutes; quota exhaustion may return the last successful result for up to 7 days with stale=true. Customer selection is limited to this connection and its account scope. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** |  | [required] |
**ad_account_id** | Option<**String**> |  |  |
**customer_id** | Option<**String**> |  |  |
**platform** | Option<**String**> |  |  |

### Return type

[**models::ListAdNegativeKeywordLists200Response**](listAdNegativeKeywordLists_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_studies

> models::ListAdStudies200Response list_ad_studies(account_id, ad_account_id, fields, limit, after)
A/B tests and lift studies

Lists the A/B tests and lift studies on a Meta ad account, with their timing and test groups.  Lists the ad account's A/B tests and lift studies (Meta's `/act_X/ad_studies`), rows returned verbatim. The default projection covers id, name, type, timing and cells with split percentages; `fields` is a raw-passthrough override.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**ad_account_id** | **String** | Meta ad account id (act_<n>). | [required] |
**fields** | Option<**String**> | Comma-separated Graph field override. Supports nested {} projections and Graph field modifiers, so a nested edge can be paged explicitly: without a .limit() modifier the expansion runs at the Meta default page size and the tail is dropped silently. |  |
**limit** | Option<**i32**> | Rows per page |  |[default to 25]
**after** | Option<**String**> | Cursor from paging.after of the previous page. |  |

### Return type

[**models::ListAdStudies200Response**](listAdStudies_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ads_business_centers

> models::ListAdsBusinessCenters200Response list_ads_business_centers(account_id)
List TikTok Business Centers

Returns the TikTok Business Centers (BCs) the connected `tiktokads` account can read. Each BC reports its advertiser count so callers can build agency-style pickers without re-walking `/v1/ads/accounts` per BC.  TikTok-only. Solo advertisers (non-agency tokens) return an empty array. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | ID of the `tiktokads` (or parent `tiktok` posting) SocialAccount | [required] |

### Return type

[**models::ListAdsBusinessCenters200Response**](listAdsBusinessCenters_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ads_instagram_accounts

> models::ListAdsInstagramAccounts200Response list_ads_instagram_accounts(account_id, ad_account_id)
List Instagram ad identities

Lists the Instagram accounts a Meta ad connection can run ads as, so you can pick the identity for a new ad.  Discovers identities through connected_instagram_accounts, Page linkage and Page-backed identities, with a best-effort business fallback. Business permission errors do not fail discovery. The resolved object uses the same profile-scoped resolver as ad creation; null means no identity was resolved. Format-specific observed-actor fallbacks at creative creation are not predicted.  Instagram accounts and Pages that other businesses share with the ad account's business as partner assets are listed with source business_partner, and Pages the ad account promotes with source promote_pages. These reads are best effort: a failure there never fails discovery. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio Meta Ads or Facebook SocialAccount ID. | [required] |
**ad_account_id** | **String** | Meta ad account ID including the act_ prefix. | [required] |

### Return type

[**models::ListAdsInstagramAccounts200Response**](listAdsInstagramAccounts_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ads_instagram_posts

> models::ListAdsInstagramPosts200Response list_ads_instagram_posts(account_id, ad_account_id, ig_user_id, limit, after)
List Instagram posts to boost

Lists posts from the Instagram account a Meta ad connection can reach, so you can boost one as an ad.  An existing Instagram post can be boosted this way without connecting the Instagram account separately. Each `posts[].id` is the existing-post id to send as `platformPostId` when creating the ad; Meta turns it into `source_instagram_media_id` on the creative.  Identity resolution reuses the same resolver as `/v1/ads/instagram-accounts`. `igUserId` is always checked against the identities the connection can reach and is never trusted as sent.  ### When no identity is reachable  The endpoint fails instead of returning an empty list, and the two causes stay apart:  - `403 reconnect_required`: the connection predates Instagram access, and the account must be reconnected granting Instagram access. Meta then omits `instagram_business_account` from the Page read rather than erroring, so it looks identical to having no data. - `422 instagram_business_account_unresolved`: the Page genuinely has no Instagram professional account linked. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio Meta Ads, Facebook or Instagram SocialAccount ID. | [required] |
**ad_account_id** | Option<**String**> | Meta ad account ID including the act_ prefix. Narrows identity resolution to the Instagram accounts reachable from this ad account. |  |
**ig_user_id** | Option<**String**> | Instagram identity to list. Must be one this connection can reach, otherwise the request is rejected with a 400. |  |
**limit** | Option<**i32**> | Number of posts to return per page. |  |[default to 25]
**after** | Option<**String**> | Opaque Meta cursor from a previous response's paging.after. |  |

### Return type

[**models::ListAdsInstagramPosts200Response**](listAdsInstagramPosts_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_advertisable_applications

> models::ListAdvertisableApplications200Response list_advertisable_applications(account_id, ad_account_id)
List advertisable apps

Lists the mobile apps a Meta ad account can promote, with their platforms and store links, for app install campaigns.  Lists applications available to a Meta ad account, their supported platforms and unmodified object store URLs. A listed app still needs a configured mobile platform and store URL to run install promotion. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio Meta Ads or Facebook SocialAccount ID. | [required] |
**ad_account_id** | **String** | Meta ad account ID including the act_ prefix. | [required] |

### Return type

[**models::ListAdvertisableApplications200Response**](listAdvertisableApplications_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_custom_conversions

> models::ListAdCustomConversions200Response list_custom_conversions(account_id, ad_account_id)
List custom conversions

The first path of `GET /v1/ads/conversions/custom-conversions` (`listAdCustomConversions`), which does the same with `accountId` as a parameter. It keeps working. 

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


## list_high_demand_periods

> models::ListHighDemandPeriods200Response list_high_demand_periods(account_id, campaign_id, ad_set_id, limit, after)
List high-demand periods

Lists the scheduled budget increases set on a Meta campaign or ad set.  Scheduled budget increases (Meta's budget-scheduling API). The Graph edge lives on the campaign and ad-set nodes only, so exactly one of `campaignId` / `adSetId` (platform ids) is required. Rows returned verbatim (budget_value, budget_value_type, time window, recurrence).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**campaign_id** | Option<**String**> | Platform campaign id. Exactly one of campaignId / adSetId. |  |
**ad_set_id** | Option<**String**> | Platform ad set id. Exactly one of campaignId / adSetId. |  |
**limit** | Option<**i32**> | Rows per page |  |[default to 25]
**after** | Option<**String**> | Cursor from paging.after of the previous page. |  |

### Return type

[**models::ListHighDemandPeriods200Response**](listHighDemandPeriods_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_managed_ad_reviews

> models::ListManagedAdReviews200Response list_managed_ad_reviews(ad_id, account_id, enrollment_id, status, limit, cursor)
List the Zernio check of ads

The Zernio check of each ad on the workspace's ad accounts by Zernio, newest first: where it stands (`stage`), the sentence to show (`message`) and, for an edit of a live ad, the edit's own check (`pendingChange`).  An ad that did not pass or was paused does not deliver and spends nothing.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. Needs a full-access key or a signed-in session (a profile-scoped key answers 403), and a role that manages the workspace's billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | Option<**String**> | Only the review for this ad (adId). |  |
**account_id** | Option<**String**> | Only reviews for this account (matches managedAdAccountId or the connected ads accountId). |  |
**enrollment_id** | Option<**String**> | Only reviews for accounts belonging to this business (enrollmentId). |  |
**status** | Option<**String**> | Only reviews with this status. |  |
**limit** | Option<**i32**> |  |  |[default to 50]
**cursor** | Option<**String**> | Opaque cursor from the previous response's pagination.nextCursor. |  |

### Return type

[**models::ListManagedAdReviews200Response**](listManagedAdReviews_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_meta_business_users

> models::ListMetaBusinessUsers200Response list_meta_business_users(account_id, business_id)
Business users

Lists the people and system users of a Meta business portfolio, with the ids you need to assign them to Pages or ad accounts.  People and system users of a Meta business portfolio, with the business-scoped ids that `POST /v1/ads/accounts/users` and `POST /v1/ads/page-users` take. The connected Meta user must be an admin of the portfolio.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**business_id** | **String** | Meta business portfolio id. | [required] |

### Return type

[**models::ListMetaBusinessUsers200Response**](listMetaBusinessUsers_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_meta_businesses

> models::ListMetaBusinesses200Response list_meta_businesses(account_id, limit, after)
Businesses list

Lists the Meta business portfolios the connected user belongs to, with their verification status.  Business Manager portfolios the connected Meta user belongs to (Meta's `/me/businesses`), rows returned verbatim (id, name, verification_status, created_time). Token-scoped, so no `adAccountId` is needed. For TikTok Business Centers use `GET /v1/ads/business-centers`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**limit** | Option<**i32**> | Rows per page |  |[default to 25]
**after** | Option<**String**> | Cursor from paging.after of the previous page. |  |

### Return type

[**models::ListMetaBusinesses200Response**](listMetaBusinesses_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_page_users

> models::ListPageUsers200Response list_page_users(account_id, page_id, business_id)
Page users of a business

Lists the people in a business portfolio who are assigned to a Facebook Page it owns or was shared as a partner.  People of a business portfolio assigned to a Facebook Page the portfolio owns or was granted as a partner (`POST /v1/accounts/{accountId}/business-partners` on the owner side).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**page_id** | **String** | Facebook Page id. | [required] |
**business_id** | **String** | Business portfolio whose people to list. | [required] |

### Return type

[**models::ListPageUsers200Response**](listPageUsers_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_tik_tok_ad_pixels

> models::ListTikTokAdPixels200Response list_tik_tok_ad_pixels(account_id, ad_account_id, advertiser_id, code)
List TikTok ad pixels

Lists pixels and their supported optimization events for a connected TikTok Ads account. The advertiser defaults to the first advertiser on the connection. Reconnect if Pixel Management permission has not been granted.  For Meta pixels, use `GET /v1/accounts/{accountId}/tracking-tags` with the `accountId` of the Meta Ads connection (platform `metaads`).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount ID. | [required] |
**ad_account_id** | Option<**String**> | Platform ad account ID (TikTok advertiser id, digits only). Defaults to the first advertiser on the connection. |  |
**advertiser_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |
**code** | Option<**String**> | Filter by a Pixel Code. |  |

### Return type

[**models::ListTikTokAdPixels200Response**](listTikTokAdPixels_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_value_rule_sets

> models::ListValueRuleSets200Response list_value_rule_sets(account_id, ad_account_id, limit, after)
List value rule sets

Lists a Meta ad account's value rule sets, which raise or lower bids for audience segments you value differently.  Lists the ad account's value rule sets (Meta's `/act_X/value_rule_set`). A value rule set adjusts the auction bid up or down for audience segments you value differently; attach one to an ad set with `valueRuleSetId` on `POST /v1/ads/create` or `PUT /v1/ads/ad-sets/{adSetId}`.  Rows are returned in the same camelCase shape the `PUT` body takes, ids included, so a set round-trips 1:1: **the update is a full replace, not a patch**, so you GET, mutate and send the whole thing back.  Limits: 6 rule sets per ad account, 10 rules per set, 4 criteria per rule.  **Rule order is semantic.** Rules are evaluated in array order and only the FIRST matching rule adjusts the bid for an overlapping audience. The order you send is the order that is stored and returned.  Eligibility: value rule sets apply only to ad sets on the `LOWEST_COST_WITHOUT_CAP` (auto-bid) or `COST_CAP` bid strategies. Meta rejects the rest server-side.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id (posting or ads variant) used to resolve the Meta token. | [required] |
**ad_account_id** | **String** | Meta ad account id (act_<n>). | [required] |
**limit** | Option<**i32**> | Rows per page |  |[default to 25]
**after** | Option<**String**> | Cursor from paging.after of the previous page. Meta does not document paging on this edge; `after` comes back null when it omits cursors. |  |

### Return type

[**models::ListValueRuleSets200Response**](listValueRuleSets_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## pause_managed_ad_account

> models::SetManagedAdAccountMonthlyCap200Response pause_managed_ad_account(account_id)
Pause an ad account by Zernio

Pauses a whole ad account by Zernio: every running campaign stops now and comes back on when you resume it (`POST /v1/ads/accounts/{accountId}/resume`). A paused account spends nothing.  Works on an account that is running or paused for its budget (`canPause`); an account you already paused is returned as it stands.  ### Errors  - 400 `invalid_field_value` on `accountId`: not an ad account by Zernio. - 409 `invalid_resource_state`: the account is neither running nor paused for its budget (still opening, paused by Zernio after a policy check, suspended, closing or closed). The message says which.  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ads account id of the ad account by Zernio. | [required] |

### Return type

[**models::SetManagedAdAccountMonthlyCap200Response**](setManagedAdAccountMonthlyCap_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## prefill_managed_ads_enrollment

> models::PrefillManagedAdsEnrollment200Response prefill_managed_ads_enrollment(prefill_managed_ads_enrollment_request)
Look up the business in a public registry

The legal name and registered address a public registry holds, to fill in the application: VIES for an EU VAT number, Companies House for a UK company number. Send `vatId` or `companyNumber`. Every field is null when no registry answered (Spain and Germany never disclose them through VIES).  Send `website` to check the site your ads will link to, as an ad reviewer meets it. Google and Meta disapprove ads to a site that fails it; it never blocks applying.  - `website.verdict`: `platform_admin` for a site builder's admin (admin.shopify.com), `password_protected`, `coming_soon`, `unreachable`, else `ok`. - `website.suggestedWebsite`: the public address an admin URL names (admin.shopify.com/store/acme gives acme.myshopify.com). - `website.industry`: `ecommerce` when the site is an online store for sure, else null. - `website` is null when the site could not be checked, and absent when none was sent.  - 429 `rate_limited`: 10 lookups a minute per workspace.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. Needs an owner or billing admin with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**prefill_managed_ads_enrollment_request** | [**PrefillManagedAdsEnrollmentRequest**](PrefillManagedAdsEnrollmentRequest.md) |  | [required] |

### Return type

[**models::PrefillManagedAdsEnrollment200Response**](prefillManagedAdsEnrollment_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## recheck_managed_ad_review

> models::RecheckManagedAdReview200Response recheck_managed_ad_review(ad_id)
Ask for a recheck of a paused ad

\"Ask for a recheck\" on an ad Zernio paused, once what the pause named is fixed: the Zernio check runs again. A pass (`passed: true`) does not switch the ad on in the response; Zernio starts reviewing it immediately and the ad stays paused until that decision completes.  ### Errors  - 404 `resource_not_found`: no review of this ad in your workspace. - 409 `invalid_resource_state`: the ad is not paused by Zernio, or it already passed its recheck. - 429 `rate_limited`: once every 15 minutes per ad, and once a day after Zernio kept it paused.  Answers 404 unless ad accounts by Zernio are enabled for your workspace and Zernio's reviewers are on. Needs a full-access key or a signed-in session (a profile-scoped key answers 403), and a role that manages the workspace's billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** | The Zernio ad id. | [required] |

### Return type

[**models::RecheckManagedAdReview200Response**](recheckManagedAdReview_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_account_call_asset

> models::RemoveAccountCallout200Response remove_account_call_asset(account_id, asset_id, stage, ad_account_id, customer_id)
Remove account call asset

Detaches a call asset from the Google Ads account level, leaving it on any campaigns or ad groups that still use it.  Removes the customer_asset attachment only. The underlying shared asset and its campaign or ad-group attachments remain. Fields go in the query string. A JSON body with the same fields is also accepted and, when sent, the query string is ignored. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio Google Ads connection id. | [required] |
**asset_id** | **String** | Numeric Google Ads asset id. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Required when the connection has multiple customers. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |

### Return type

[**models::RemoveAccountCallout200Response**](removeAccountCallout_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_account_callout

> models::RemoveAccountCallout200Response remove_account_callout(account_id, asset_id, stage, ad_account_id, customer_id)
Remove account callout

Detaches a callout from the Google Ads account level, leaving it on any campaigns or ad groups that still use it.  Removes the customer_asset attachment only. The underlying shared asset and its campaign or ad-group attachments remain. Fields go in the query string. A JSON body with the same fields is also accepted and, when sent, the query string is ignored. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio Google Ads connection id. | [required] |
**asset_id** | **String** | Numeric Google Ads asset id. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Required when the connection has multiple customers. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |

### Return type

[**models::RemoveAccountCallout200Response**](removeAccountCallout_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_account_sitelink

> models::RemoveAccountCallout200Response remove_account_sitelink(account_id, asset_id, stage, ad_account_id, customer_id)
Remove account sitelink

Detaches a sitelink from the Google Ads account level, leaving it on any campaigns or ad groups that still use it.  Removes the customer_asset attachment only. The underlying shared asset and its campaign or ad-group attachments remain. Fields go in the query string. A JSON body with the same fields is also accepted and, when sent, the query string is ignored. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio Google Ads connection id. | [required] |
**asset_id** | **String** | Numeric Google Ads asset id. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Required when the connection has multiple customers. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |

### Return type

[**models::RemoveAccountCallout200Response**](removeAccountCallout_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_account_structured_snippet

> models::RemoveAccountCallout200Response remove_account_structured_snippet(account_id, asset_id, stage, ad_account_id, customer_id)
Remove account snippet

Detaches a structured snippet from the Google Ads account level, leaving it on any campaigns or ad groups that still use it.  Removes the customer_asset attachment only. The underlying shared asset and its campaign or ad-group attachments remain. Fields go in the query string. A JSON body with the same fields is also accepted and, when sent, the query string is ignored. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio Google Ads connection id. | [required] |
**asset_id** | **String** | Numeric Google Ads asset id. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Required when the connection has multiple customers. |  |
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers |  |

### Return type

[**models::RemoveAccountCallout200Response**](removeAccountCallout_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_ad_account_user

> models::RemoveAdAccountUser200Response remove_ad_account_user(account_id, ad_account_id, user_id, stage)
Remove a user from an ad account

Removes a person's access to a Meta ad account assigned through your business portfolio. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id used to resolve the Meta token. | [required] |
**ad_account_id** | **String** | Meta ad account id (act_<n>). | [required] |
**user_id** | **String** | Business-scoped user id. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |

### Return type

[**models::RemoveAdAccountUser200Response**](removeAdAccountUser_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_ad_label

> models::RemoveAdLabel200Response remove_ad_label(label_id, account_id, stage, ad_account_id, customer_id)
Remove a Google Ads label

Deletes a Google Ads label and removes it from everything it was attached to.  Google drops it from every campaign, ad group, ad and keyword it was attached to. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**label_id** | **String** | Google label id | [required] |
**account_id** | **String** | Zernio SocialAccount id (Google Ads) | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |
**ad_account_id** | Option<**String**> | Google customer id. Required when the connection has multiple customers. |  |
**customer_id** | Option<**String**> | Alias of adAccountId |  |

### Return type

[**models::RemoveAdLabel200Response**](removeAdLabel_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_page_user

> models::RemovePageUser200Response remove_page_user(account_id, page_id, user_id, stage)
Remove a user from a Page

Removes a person's access to a Facebook Page assigned through your business portfolio. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Zernio SocialAccount id used to resolve the Meta token. | [required] |
**page_id** | **String** | Facebook Page id. | [required] |
**user_id** | **String** | Business-scoped user id. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |

### Return type

[**models::RemovePageUser200Response**](removePageUser_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## replace_ad_negative_keyword_list_keywords

> models::ReplaceAdNegativeKeywordListKeywords200Response replace_ad_negative_keyword_list_keywords(list_id, replace_ad_negative_keyword_list_keywords_request, idempotency_key)
Replace negative list keywords

Replaces all keywords in a shared Google Ads negative keyword list (or clears it), affecting every campaign that uses the list.  - Existing keywords are diffed by normalized text and match type. - Creates and removals are applied atomically in one mutation. Unchanged criteria retain their ids. - Send an empty keywords array to clear the list. - Changes affect every campaign using this list.  ### Quota  Each create or removal consumes one daily operation; the entire batch must fit the remaining quota. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_id** | **String** |  | [required] |
**replace_ad_negative_keyword_list_keywords_request** | [**ReplaceAdNegativeKeywordListKeywordsRequest**](ReplaceAdNegativeKeywordListKeywordsRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::ReplaceAdNegativeKeywordListKeywords200Response**](replaceAdNegativeKeywordListKeywords_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## reply_to_ad_comment

> models::ReplyToAdComment200Response reply_to_ad_comment(ad_id, comment_id, reply_to_ad_comment_request, since, until)
Reply to an ad comment

Reply to a first-level TikTok ad comment. Replies to replies are rejected. The response commentId identifies the new reply.  This operation is not idempotent; do not blindly retry an uncertain response.  ### Requirements  - Requires Ads access. The ad is resolved within the caller's accessible profiles. - Requires a TT_USER or CUSTOMIZED_USER identity with comment-management permission.  ### Identity resolution  Unknown identity and video item fields are resolved only when needed for this action, then persisted for reuse. Comment-specific fields take precedence.  - 404 ad_not_found: TikTok no longer returns the ad needed to resolve identity. Check deletion or archival in TikTok Ads Manager. Listing can still succeed. - 403 feature_not_available: unsupported or unavailable identity. - 403 insufficient_permissions: denied access to ad details, with reconnect guidance and the upstream platformError.  ### Comment verification  Before moderation, Zernio verifies that the comment belongs to this ad using TikTok's ad-group comment listing.  - The default search window is the last 30 days. - Use since/until for older comments, with at most 30 days between the dates. - Lookups scan at most 2,000 ad-group comments; narrow the date window if exceeded.  ### Meta  Meta returns 501 feature_not_available with guidance to use the existing inbox comment endpoints and the account/post IDs from GET /v1/ads/{adId}/comments. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**ad_id** | **String** | Internal Zernio ad ID or indexed platform ad ID. | [required] |
**comment_id** | **String** | TikTok comment ID from the ad comment listing. A Meta comment ID (post_comment) answers 501 with the inbox comment endpoints to use. | [required] |
**reply_to_ad_comment_request** | [**ReplyToAdCommentRequest**](ReplyToAdCommentRequest.md) |  | [required] |
**since** | Option<**String**> | Start date of the comment lookup window, as YYYY-MM-DD or an ISO 8601 date-time with Z or an offset (its UTC date is used). Defaults to 30 days before until. |  |
**until** | Option<**String**> | End date of the comment lookup window, as YYYY-MM-DD or an ISO 8601 date-time with Z or an offset (its UTC date is used). Defaults to today in UTC. |  |

### Return type

[**models::ReplyToAdComment200Response**](replyToAdComment_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## resend_managed_ads_verification

> models::ResendManagedAdsVerification200Response resend_managed_ads_verification(request_body)
Deprecated no-op; email verification codes are no longer sent

Deprecated compatibility no-op. Email verification codes are no longer required or sent; accepts and ignores any body, mutates nothing, and returns `{ deprecated: true, sent: false, message }`.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. Needs an owner or billing admin with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**request_body** | Option<[**std::collections::HashMap<String, serde_json::Value>**](SerdeJson__Value.md)> |  |  |

### Return type

[**models::ResendManagedAdsVerification200Response**](resendManagedAdsVerification_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## resume_managed_ad_account

> models::SetManagedAdAccountMonthlyCap200Response resume_managed_ad_account(account_id)
Resume an ad account by Zernio

Ends your pause of an ad account by Zernio (`canResume`): the campaigns that were running when you paused it switch back on immediately in the background, once the balance allows. An account that is running or paused for its budget (balance or spend limit) is returned as it stands.  ### Errors  - 400 `invalid_field_value` on `accountId`: not an ad account by Zernio. - 409 `invalid_resource_state`: the account is not paused by you and not running (still opening, paused by Zernio after a policy check, suspended, closing or closed). The message says which.  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ads account id of the ad account by Zernio. | [required] |

### Return type

[**models::SetManagedAdAccountMonthlyCap200Response**](setManagedAdAccountMonthlyCap_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## revoke_ad_account_user_invitation

> models::RevokeAdAccountUserInvitation200Response revoke_ad_account_user_invitation(account_id, ad_account_id, invitation_id, stage)
Revoke a user access invitation

Withdraws an email invitation to a Google Ads account that has not been accepted yet.  Removes the invitation `invitationId` (from GET on this path) from `adAccountId`. It no longer works from the email, and the address can be invited again.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Google ads SocialAccount id. | [required] |
**ad_account_id** | **String** | Google Ads customer id, digits only. | [required] |
**invitation_id** | **String** | Numeric invitation id from GET /v1/ads/accounts/user-invitations. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |

### Return type

[**models::RevokeAdAccountUserInvitation200Response**](revokeAdAccountUserInvitation_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## set_managed_ad_account_monthly_cap

> models::SetManagedAdAccountMonthlyCap200Response set_managed_ad_account_monthly_cap(account_id, set_managed_ad_account_monthly_cap_request)
Set the monthly cap of an ad account by Zernio

Sets, or removes with null, your own monthly spend cap on an ad account by Zernio, in USD cents. The month is the calendar month in the account's time zone.  Zernio pauses the account before it passes the cap (`GET /v1/ads/budget` shows `pause.reason: monthly_limit`) and switches it back on on the 1st of the month, once the cap is removed, or once it is raised so this month's spend sits more than 10% below it.  Spend the network reports late can still land a little over it.  ### Errors  - 400 `invalid_field_value` on `accountId`: not an ad account by Zernio. - 409 `invalid_resource_state`: the account is closed.  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace. Needs an owner or billing admin of that workspace with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ads account id of the ad account by Zernio. | [required] |
**set_managed_ad_account_monthly_cap_request** | [**SetManagedAdAccountMonthlyCapRequest**](SetManagedAdAccountMonthlyCapRequest.md) |  | [required] |

### Return type

[**models::SetManagedAdAccountMonthlyCap200Response**](setManagedAdAccountMonthlyCap_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## set_up_ad_account_billing

> models::SetUpAdAccountBilling200Response set_up_ad_account_billing(set_up_ad_account_billing_request)
Set up ad account billing (monthly invoicing)

Bills a Google Ads account to a monthly invoicing payments account of a manager above it, and proposes its account budget, so the account can serve without anyone opening Google Ads.  ### Monthly invoicing only  Google's API cannot add a card or other payment method. So `paymentsAccountId` must be one of the manager's monthly invoicing (consolidated billing) payments accounts listed by GET /v1/ads/accounts/billing.  A manager without monthly invoicing has none, and billing has to be added in Google Ads instead.  ### What it creates  1. A billing setup (Google's BillingSetupService) that starts now on that payments account. 2. An account budget proposal that starts now and never ends: unlimited by default, or capped at `spendingLimit` in the account currency.  Google reviews the budget offline, usually within an hour. Until then the setup reads `APPROVED_HELD` and ads do not serve.  ### Existing billing  This call never replaces existing billing. It is refused with 409 when:  - the customer's current billing setup already has a budget; - the customer is billed to another payments account.  A current setup on the same payments account without a budget (for example after a budget rejection) is reused, so resending the same request finishes it.  ### Retries and validation  Not idempotent and never retried: after a 502 with details.creationStatus=unknown, read GET /v1/ads/accounts/billing before retrying.  Google has no dry run for billing setups. So `validateOnly: true` checks the payments account and the existing billing without creating anything, and asks Google to validate the budget when a setup would be reused. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**set_up_ad_account_billing_request** | [**SetUpAdAccountBillingRequest**](SetUpAdAccountBillingRequest.md) |  | [required] |

### Return type

[**models::SetUpAdAccountBilling200Response**](setUpAdAccountBilling_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## start_managed_merchant_center

> models::StartManagedMerchantCenter200Response start_managed_merchant_center(platform, managed_ad_account_id, start_managed_merchant_center_request)
Set up Merchant Center for a Google ad account by Zernio

Opens the account's Merchant Center under Zernio's, fed by a connected Shopify or WooCommerce store (Zernio serves its feed) or by a product feed URL, and answers the meta tag and the DNS record that prove the website is yours.  Add one, then call `POST .../merchant-center/check`; Zernio also re-checks every 15 minutes. Send `storeAccountId` or `feedUrl`, not both. Repeating it for the same website answers the Merchant Center as it stands.  ### Errors  - 400 `invalid_field_value` on `storeAccountId`: not a Shopify or WooCommerce store connected in the account's workspace. - 409 `invalid_resource_state`: the account is not open, it is set up for another website, or another ad account by Zernio holds this website. - 503 `temporarily_unavailable`: Merchant Center is not available yet.  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace, and for an account you cannot reach. Needs an owner or billing admin of that workspace with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**platform** | **String** |  | [required] |
**managed_ad_account_id** | **String** | The ad account by Zernio's id. | [required] |
**start_managed_merchant_center_request** | [**StartManagedMerchantCenterRequest**](StartManagedMerchantCenterRequest.md) |  | [required] |

### Return type

[**models::StartManagedMerchantCenter200Response**](startManagedMerchantCenter_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## stop_managed_ad_account_spend

> models::SetManagedAdAccountMonthlyCap200Response stop_managed_ad_account_spend(account_id)
Stop all ad spend on an ad account by Zernio

\"Stop all ad spend\": pauses every running campaign of an ad account by Zernio and leaves the account open. Switch campaigns back on one by one. To pause and later resume the whole account, use `POST /v1/ads/accounts/{accountId}/pause`.  ### Errors  - 400 `invalid_field_value` on `accountId`: not an ad account by Zernio. - 409 `invalid_resource_state`: the account is closed or was never created at the network.  Answers 404 unless ad accounts by Zernio are enabled for the account's workspace.  Ads access is included on usage-based plans; on a legacy plan, switch to usage-based billing. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | The ads account id of the ad account by Zernio. | [required] |

### Return type

[**models::SetManagedAdAccountMonthlyCap200Response**](setManagedAdAccountMonthlyCap_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_account_call_assets

> models::UpdateAccountCallouts200Response update_account_call_assets(update_account_call_assets_request)
Update account call assets

Edits existing Google Ads call assets in place; the change applies everywhere that call asset is used.  Send updates with assetResourceName and the fields to change. An asset is shared: changes affect every attachment using it. Send countryCode and phoneNumber on every update. Omitted optional fields stay unchanged. The operation consumes the Google operations budget and invalidates affected cached lists. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_account_call_assets_request** | [**UpdateAccountCallAssetsRequest**](UpdateAccountCallAssetsRequest.md) |  | [required] |

### Return type

[**models::UpdateAccountCallouts200Response**](updateAccountCallouts_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_account_callouts

> models::UpdateAccountCallouts200Response update_account_callouts(update_account_callouts_request)
Update account callouts

Edits existing Google Ads callouts in place; the change applies everywhere that callout is used.  Send updates with assetResourceName and the fields to change. An asset is shared: changes affect every attachment using it. Omitted fields stay unchanged. The operation consumes the Google operations budget and invalidates affected cached lists. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_account_callouts_request** | [**UpdateAccountCalloutsRequest**](UpdateAccountCalloutsRequest.md) |  | [required] |

### Return type

[**models::UpdateAccountCallouts200Response**](updateAccountCallouts_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_account_sitelinks

> models::UpdateAccountCallouts200Response update_account_sitelinks(update_account_sitelinks_request)
Update account sitelinks

Edits existing Google Ads sitelinks in place; the change applies everywhere that sitelink is used.  Send updates with assetResourceName and the fields to change. An asset is shared: changes affect every attachment using it. Omitted fields stay unchanged. The operation consumes the Google operations budget and invalidates affected cached lists. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_account_sitelinks_request** | [**UpdateAccountSitelinksRequest**](UpdateAccountSitelinksRequest.md) |  | [required] |

### Return type

[**models::UpdateAccountCallouts200Response**](updateAccountCallouts_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_account_structured_snippets

> models::UpdateAccountCallouts200Response update_account_structured_snippets(update_account_structured_snippets_request)
Update account snippets

Edits existing Google Ads structured snippets in place; the change applies everywhere that snippet is used.  Send updates with assetResourceName and the fields to change. An asset is shared: changes affect every attachment using it. Omitted fields stay unchanged. The operation consumes the Google operations budget and invalidates affected cached lists. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_account_structured_snippets_request** | [**UpdateAccountStructuredSnippetsRequest**](UpdateAccountStructuredSnippetsRequest.md) |  | [required] |

### Return type

[**models::UpdateAccountCallouts200Response**](updateAccountCallouts_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_account

> models::UpdateAdAccount200Response update_ad_account(update_ad_account_request)
Update ad account settings

Changes a Meta ad account's name, spend cap or default EU DSA beneficiary and payor.  Pass any combination of fields. On Google Ads, only URL tracking fields apply (see below). Other platforms return 400.  ### Spend cap  `spendCap` is the total the account may spend before Meta pauses every campaign in it, in whole units of the account currency.  - `spendCap: null` removes the cap. - `resetAmountSpent: true` restarts the amount counted against it from zero. - Meta allows 10 spend cap changes per ad account per day (`spendCap`, `resetAmountSpent` and `spendCap: null` all count). Past that the call answers 429 `spend_cap_change_limit_reached` at once, and retrying fails until Meta's window resets.  When `name`, `spendCap` or `resetAmountSpent` is passed, the response carries `settings`: the account's finances re-read after the write (same shape as `GET /v1/ads/accounts/finance`). The effective cap can be confirmed in one call.  ### DSA defaults  Sets the default DSA beneficiary and payor on the ad account (EU DSA, Article 26). Set them once and every EU-targeted call to `/v1/ads/create`, `/v1/ads/boost` and `/v1/ads/ctwa` on that ad account can omit `dsaBeneficiary`/`dsaPayor`: Meta applies the defaults automatically.  The values are written to the ad account on Meta, the same setting Ads Manager edits. Nothing is stored in Zernio, and defaults already set in Ads Manager work identically.  Zernio never guesses these values for you. Beneficiary and payor are legal disclosures shown to EU users, so you must provide the entity names explicitly. Use `GET /v1/ads/dsa-recommendations` to offer suggestions in your UI.  If `defaultDsaPayor` is omitted, the beneficiary is also set as the payor. That covers the common case where the same entity benefits from and pays for the ads. Read the current values back with `GET /v1/ads/dsa-defaults`.  ### Google: account-level URL tracking  On a Google Ads connection, `adAccountId` is the customer id and only `trackingUrlTemplate` / `finalUrlSuffix` are accepted (the Meta fields return 400).  - They write `customer.tracking_url_template` and `customer.final_url_suffix`, one update mask leaf per field sent. - An empty string clears the field. - The response carries `urlTracking` with the values written.  For one campaign, send the same fields to PUT /v1/ads/campaigns/{campaignId}. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_ad_account_request** | [**UpdateAdAccountRequest**](UpdateAdAccountRequest.md) |  | [required] |

### Return type

[**models::UpdateAdAccount200Response**](updateAdAccount_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_account_manager_link

> models::GoogleAdsManagerLink update_ad_account_manager_link(update_ad_account_manager_link_request)
Accept, decline, cancel or end a manager link

Accepts, declines or cancels a Google Ads manager invitation, or ends an existing manager-client link.  Changes one manager-client link, identified by `managerCustomerId`, `clientCustomerId` and `managerLinkId` (all from GET /v1/ads/accounts/hierarchy).  ### Actions  - `accept` and `decline`: answer a pending invitation as the client (CustomerManagerLinkService). The connection's Google user needs direct access to the client account; access through a manager is not enough, because the link does not exist yet. - `cancel`: withdraws a pending invitation, as the manager (CustomerClientLinkService). - `unlink`: ends an active link, as the manager (CustomerClientLinkService).  Send `validateOnly: true` to have Google check the change without applying it. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_ad_account_manager_link_request** | [**UpdateAdAccountManagerLinkRequest**](UpdateAdAccountManagerLinkRequest.md) |  | [required] |

### Return type

[**models::GoogleAdsManagerLink**](GoogleAdsManagerLink.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_label

> models::UpdateAdLabel200Response update_ad_label(label_id, update_ad_label_request)
Update a Google Ads label

Changes a Google Ads label's name, color or description.  Only the fields sent are written. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**label_id** | **String** | Google label id | [required] |
**update_ad_label_request** | [**UpdateAdLabelRequest**](UpdateAdLabelRequest.md) |  | [required] |

### Return type

[**models::UpdateAdLabel200Response**](updateAdLabel_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_negative_keyword_list

> models::UpdateAdNegativeKeywordList200Response update_ad_negative_keyword_list(list_id, update_ad_negative_keyword_list_request, idempotency_key)
Rename a negative keyword list

Renames a shared Google Ads negative keyword list without changing its keywords or the campaigns using it.  Keywords and campaign associations are unchanged. Use the keywords endpoint to edit the desired keyword set. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**list_id** | **String** |  | [required] |
**update_ad_negative_keyword_list_request** | [**UpdateAdNegativeKeywordListRequest**](UpdateAdNegativeKeywordListRequest.md) |  | [required] |
**idempotency_key** | Option<**String**> | Optional client-generated unique key (e.g. a UUID) that makes retries safe.  - Same key + same body: replays the original response. - Same key + different body: 422. - Key still processing: 409.  A request cut off mid-handler (e.g. by a function timeout) can leave its key in progress, answering 409 until the key expires after 24 hours.  On the Ads create, boost and duplicate endpoints, a same-body retry runs again once the cut-off request started more than 15 minutes ago.  |  |

### Return type

[**models::UpdateAdNegativeKeywordList200Response**](updateAdNegativeKeywordList_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_managed_ads_enrollment

> models::UpdateManagedAdsEnrollment200Response update_managed_ads_enrollment(update_managed_ads_enrollment_request)
Add verification details to the application

Adds what Google's advertiser verification asked for to the workspace's live application: the registered address, the company registration document, or the photo ID of the business's authorized representative. Send at least one.  Upload a document first with `POST /v1/ads/managed/enrollment/document`, then send its `documentKey` here.  ### Errors  - 400 `invalid_field_value` on a document key: not this workspace's upload, not uploaded yet, or not a PDF, JPEG or PNG of at most 10 MB. - 400 `missing_required_field` on `enrollmentId` (`details.reason: enrollment_required`): several businesses qualify; send `enrollmentId`. `details.enrollments` lists them. - 409 `invalid_resource_state`: the workspace has no live application.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. Needs an owner or billing admin with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**update_managed_ads_enrollment_request** | [**UpdateManagedAdsEnrollmentRequest**](UpdateManagedAdsEnrollmentRequest.md) |  | [required] |

### Return type

[**models::UpdateManagedAdsEnrollment200Response**](updateManagedAdsEnrollment_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_value_rule_set

> models::UpdateValueRuleSet200Response update_value_rule_set(value_rule_set_id, update_value_rule_set_request)
Replace a value rule set

Replaces a Meta value rule set with the rules you send, so any rule left out is deleted.  **THIS IS A FULL REPLACE, NOT A PATCH.** Meta's update is declarative: the body you send becomes the rule set.  - `GET /v1/ads/value-rule-sets/{valueRuleSetId}` FIRST. - Keep a rule or criterion by echoing its `id`. - Create one by including the object WITHOUT an `id`. - Delete one by OMITTING it from the array. There is no warning and no undo.  `name` and `rules` are both required for exactly this reason: a partial body would silently destroy every rule left out.  **Rule order is semantic**: the array order you send is the evaluation order, and only the first matching rule adjusts the bid for an overlapping audience.  Existing rule sets created elsewhere may contain `LOCATION_DMA` criteria. Those went inert on 2026-06-22 and are rejected here; migrate them to `LOCATION_COMSCORE_MARKET`.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**value_rule_set_id** | **String** | Platform value rule set id. | [required] |
**update_value_rule_set_request** | [**UpdateValueRuleSetRequest**](UpdateValueRuleSetRequest.md) |  | [required] |

### Return type

[**models::UpdateValueRuleSet200Response**](updateValueRuleSet_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## verify_managed_ads_contact_email

> models::VerifyManagedAdsContactEmail200Response verify_managed_ads_contact_email(request_body)
Deprecated no-op; email verification codes are no longer required

Deprecated compatibility no-op. Email verification codes are no longer required or verified; accepts and ignores any body, mutates nothing, and returns `{ deprecated: true, sent: false, message }`.  Answers 404 unless ad accounts by Zernio are enabled for your workspace. Needs an owner or billing admin with access to every profile, through a full-access key or a signed-in session. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**request_body** | Option<[**std::collections::HashMap<String, serde_json::Value>**](SerdeJson__Value.md)> |  |  |

### Return type

[**models::VerifyManagedAdsContactEmail200Response**](verifyManagedAdsContactEmail_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## withdraw_ad_account_user_invitation_approval

> models::WithdrawAdAccountUserInvitationApproval200Response withdraw_ad_account_user_invitation_approval(account_id, ad_account_id, multi_party_auth_review_id, stage)
Withdraw an invitation awaiting multi-party approval

Cancels an email invitation that Google is still holding for a second admin's approval, so the same address can be invited again right away.  It resolves the review `multiPartyAuthReviewId` (from POST /v1/ads/accounts/user-invitations or GET on this path) to `REVOKED` through Google's MultiPartyAuthReviewService.  Only the Google user who sent the invitation can withdraw it, and only while no admin has approved or rejected it. Otherwise Google refuses and this returns a 400.  Without a withdrawal, Google refuses a new invitation to the address until the review is resolved or expires. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**account_id** | **String** | Google ads SocialAccount id. | [required] |
**ad_account_id** | **String** | Google Ads customer id, digits only. | [required] |
**multi_party_auth_review_id** | **String** | Numeric review id from POST /v1/ads/accounts/user-invitations or GET /v1/ads/accounts/user-invitations/pending-approvals. | [required] |
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. |  |

### Return type

[**models::WithdrawAdAccountUserInvitationApproval200Response**](withdrawAdAccountUserInvitationApproval_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

