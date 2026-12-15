# Corporate Reputation (PLS-SEM primer) - Sembery report

## Model fit

_SRMR: 0.074; converged: true; iterations: 5_

| Field | Value |
| --- | --- |
| SRMR | 0.074 |
| Converged | true |
| Iterations | 5 |

## Validity and reliability

| Construct | Mode | Cronbach alpha | rho_A | rho_C | AVE | R2 |
| --- | --- | --- | --- | --- | --- | --- |
| COMP | A | 0.776 | 0.832 | 0.865 | 0.681 | 0.000 |
| LIKE | A | 0.831 | 0.836 | 0.899 | 0.747 | 0.000 |
| CUSA | A | 1.000 | 1.000 | 1.000 | 1.000 | 0.295 |
| CUSL | A | 0.831 | 0.839 | 0.899 | 0.748 | 0.562 |

## Path coefficients

| From | To | Direct | Indirect | Total |
| --- | --- | --- | --- | --- |
| COMP | CUSA | 0.162 | 0.000 | 0.162 |
| COMP | CUSL | 0.009 | 0.082 | 0.091 |
| LIKE | CUSA | 0.424 | 0.000 | 0.424 |
| LIKE | CUSL | 0.342 | 0.214 | 0.556 |
| CUSA | CUSL | 0.504 | 0.000 | 0.504 |

## Fornell-Larcker criterion

| Construct | COMP | LIKE | CUSA | CUSL |
| --- | --- | --- | --- | --- |
| COMP | 0.825 | 0.645 | 0.436 | 0.450 |
| LIKE | 0.645 | 0.864 | 0.528 | 0.615 |
| CUSA | 0.436 | 0.528 | 1.000 | 0.689 |
| CUSL | 0.450 | 0.615 | 0.689 | 0.865 |

## HTMT

| Construct | COMP | LIKE | CUSA | CUSL |
| --- | --- | --- | --- | --- |
| COMP | 1.000 | 0.780 | 0.000 | 0.532 |
| LIKE | 0.780 | 1.000 | 0.000 | 0.737 |
| CUSA | 0.000 | 0.000 | 1.000 | 0.000 |
| CUSL | 0.532 | 0.737 | 0.000 | 1.000 |

## Outer weights and loadings

| Construct | Indicator | Weight | Loading |
| --- | --- | --- | --- |
| COMP | comp_1 | 0.536 | 0.858 |
| COMP | comp_2 | 0.340 | 0.798 |
| COMP | comp_3 | 0.328 | 0.818 |
| LIKE | like_1 | 0.418 | 0.879 |
| LIKE | like_2 | 0.378 | 0.870 |
| LIKE | like_3 | 0.360 | 0.843 |
| CUSA | cusa | 1.000 | 1.000 |
| CUSL | cusl_1 | 0.369 | 0.833 |
| CUSL | cusl_2 | 0.420 | 0.917 |
| CUSL | cusl_3 | 0.365 | 0.843 |

## Bootstrap: Summary

| Field | Value |
| --- | --- |
| level | 0.95 |
| samples | 200 |
| successful | 200 |

## Bootstrap: Htmt

| construct_a | construct_b | summary |
| --- | --- | --- |
| COMP | LIKE | {"bias":0.00323866963380004,"ci_high":0.8519918117602692,"ci_low":0.7016695191844874,"estimate":0.7797567142878261,"mean |
| COMP | CUSA | {"bias":0.0,"ci_high":0.0,"ci_low":0.0,"estimate":0.0,"mean":0.0,"p":1.0,"se":0.0,"t":0.0} |
| COMP | CUSL | {"bias":0.002576943337848525,"ci_high":0.6225770397529229,"ci_low":0.4211906335063853,"estimate":0.532490967933289,"mean |
| LIKE | CUSA | {"bias":0.0,"ci_high":0.0,"ci_low":0.0,"estimate":0.0,"mean":0.0,"p":1.0,"se":0.0,"t":0.0} |
| LIKE | CUSL | {"bias":0.0028589683164570445,"ci_high":0.7998273127794636,"ci_low":0.6387785759311464,"estimate":0.7366659395024966,"me |
| CUSA | CUSL | {"bias":0.0,"ci_high":0.0,"ci_low":0.0,"estimate":0.0,"mean":0.0,"p":1.0,"se":0.0,"t":0.0} |

## Bootstrap: Loadings

| construct | indicator | summary |
| --- | --- | --- |
| COMP | comp_1 | {"bias":0.003887804024107933,"ci_high":0.8813446311145654,"ci_low":0.821739367504246,"estimate":0.8577187936126793,"mean |
| COMP | comp_2 | {"bias":-0.0039479434806249936,"ci_high":0.852870034991736,"ci_low":0.7492577427422924,"estimate":0.7984525544909884,"me |
| COMP | comp_3 | {"bias":-0.0023095238961183817,"ci_high":0.8626692902285334,"ci_low":0.7299354674614317,"estimate":0.8176410781365991,"m |
| LIKE | like_1 | {"bias":0.0010301105672628763,"ci_high":0.902218342645412,"ci_low":0.8354477726506391,"estimate":0.8793263263500012,"mea |
| LIKE | like_2 | {"bias":0.0004355445797844526,"ci_high":0.8998331426708821,"ci_low":0.8246966007237845,"estimate":0.8702392872411344,"me |
| LIKE | like_3 | {"bias":-0.0009170406183502956,"ci_high":0.8778180520888199,"ci_low":0.7933573145718948,"estimate":0.8430364357509991,"m |
| CUSA | cusa | {"bias":-2.220446049250313e-16,"ci_high":1.0000000000000022,"ci_low":0.999999999999998,"estimate":1.0000000000000002,"me |
| CUSL | cusl_1 | {"bias":-0.001347013218522264,"ci_high":0.869920654920117,"ci_low":0.7833630695967191,"estimate":0.8328271905693103,"mea |
| CUSL | cusl_2 | {"bias":-0.0003576066914585674,"ci_high":0.9357781439438452,"ci_low":0.8897451775353257,"estimate":0.9172731945776964,"m |
| CUSL | cusl_3 | {"bias":-0.002680687916290281,"ci_high":0.8818214074971982,"ci_low":0.7804020736166459,"estimate":0.8427695282424013,"me |

## Bootstrap: Metrics

| alpha | ave | construct | rho_a | rho_c |
| --- | --- | --- | --- | --- |
| {"bias":0.0008336742575383305,"ci_high":0.8197018613540612,"ci_low":0.7286287048083464,"estimate":0.7760282730392509,"me | {"bias":-0.0004323465583512265,"ci_high":0.7291779335917726,"ci_low":0.6248050421629894,"estimate":0.680581647781985,"me | COMP | {"bias":0.014143446785873317,"ci_high":0.8856118698930221,"ci_low":0.7607342850803904,"estimate":0.8318793120730344,"mea | {"bias":-0.0007038101296237276,"ci_high":0.8916174364014897,"ci_low":0.8348367623716839,"estimate":0.8646150531746245,"m |
| {"bias":0.0002328247092460156,"ci_high":0.8643906544403592,"ci_low":0.7941924823462214,"estimate":0.8309866384202821,"me | {"bias":0.0006795223372395576,"ci_high":0.7862126366503907,"ci_low":0.7080064680331558,"estimate":0.747080545757965,"mea | LIKE | {"bias":0.0034996557471850265,"ci_high":0.8651137804316367,"ci_low":0.7835983679086354,"estimate":0.8360572903982849,"me | {"bias":0.00014363122721694488,"ci_high":0.916877924315478,"ci_low":0.8790702409398604,"estimate":0.8985663776708586,"me |
| {"bias":0.0,"ci_high":1.0,"ci_low":1.0,"estimate":1.0,"mean":1.0,"p":1.0,"se":0.0,"t":0.0} | {"bias":-4.440892098500626e-16,"ci_high":1.0000000000000044,"ci_low":0.9999999999999958,"estimate":1.0000000000000004,"m | CUSA | {"bias":0.0,"ci_high":1.0,"ci_low":1.0,"estimate":1.0,"mean":1.0,"p":1.0,"se":0.0,"t":0.0} | {"bias":0.0,"ci_high":1.0,"ci_low":1.0,"estimate":1.0,"mean":1.0,"p":1.0,"se":0.0,"t":0.0} |
| {"bias":-0.0025475331554417613,"ci_high":0.8746945702095796,"ci_low":0.782566308578591,"estimate":0.8309881695840404,"me | {"bias":-0.002047600028896368,"ci_high":0.8000912146702875,"ci_low":0.6982303776687063,"estimate":0.7484172401920874,"me | CUSL | {"bias":-0.0005443817166576048,"ci_high":0.8707771025831058,"ci_low":0.7942258934091009,"estimate":0.8390415081583812,"m | {"bias":-0.0012456651235416285,"ci_high":0.9230198848626344,"ci_low":0.8738114593233948,"estimate":0.8990670939514809,"m |

## Bootstrap: Paths

| direct | from | indirect | to | total |
| --- | --- | --- | --- | --- |
| {"bias":-0.0005871936967873082,"ci_high":0.26739768124769864,"ci_low":0.027700420448294297,"estimate":0.1620512249090520 | COMP | {"bias":0.0,"ci_high":0.0,"ci_low":0.0,"estimate":0.0,"mean":0.0,"p":1.0,"se":0.0,"t":0.0} | CUSA | {"bias":-0.0005871936967873082,"ci_high":0.26739768124769864,"ci_low":0.027700420448294297,"estimate":0.1620512249090520 |
| {"bias":0.0007851738393043761,"ci_high":0.5389333425693618,"ci_low":0.3159647889440917,"estimate":0.4238696061049236,"me | LIKE | {"bias":0.0,"ci_high":0.0,"ci_low":0.0,"estimate":0.0,"mean":0.0,"p":1.0,"se":0.0,"t":0.0} | CUSA | {"bias":0.0007851738393043761,"ci_high":0.5389333425693618,"ci_low":0.3159647889440917,"estimate":0.4238696061049236,"me |
| {"bias":0.002372376701433941,"ci_high":0.09591121794428518,"ci_low":-0.1150719101301382,"estimate":0.009174543132545772, | COMP | {"bias":-0.0001779769411696247,"ci_high":0.13955028888782803,"ci_low":0.020483247539404795,"estimate":0.0817493832155772 | CUSL | {"bias":0.0021943997602642956,"ci_high":0.19921793463664672,"ci_low":-0.060112908768040825,"estimate":0.0909239263481230 |
| {"bias":0.001265324676159918,"ci_high":0.4564000629728655,"ci_low":0.24095878716981128,"estimate":0.342069436585268,"mea | LIKE | {"bias":0.0004572948275603228,"ci_high":0.2852391497254534,"ci_low":0.15121687702908704,"estimate":0.21382793547135728," | CUSL | {"bias":0.001722619503720102,"ci_high":0.6736119184607219,"ci_low":0.4306976696400449,"estimate":0.5558973720566253,"mea |
| {"bias":-0.00002612685430458672,"ci_high":0.5707144795232856,"ci_low":0.4151088669394819,"estimate":0.5044663084864519," | CUSA | {"bias":0.0,"ci_high":0.0,"ci_low":0.0,"estimate":0.0,"mean":0.0,"p":1.0,"se":0.0,"t":0.0} | CUSL | {"bias":-0.00002612685430458672,"ci_high":0.5707144795232856,"ci_low":0.4151088669394819,"estimate":0.5044663084864519," |

## Bootstrap: R2

| construct | summary |
| --- | --- |
| COMP | {"bias":0.0,"ci_high":0.0,"ci_low":0.0,"estimate":0.0,"mean":0.0,"p":1.0,"se":0.0,"t":0.0} |
| LIKE | {"bias":0.0,"ci_high":0.0,"ci_low":0.0,"estimate":0.0,"mean":0.0,"p":1.0,"se":0.0,"t":0.0} |
| CUSA | {"bias":0.004647709419543289,"ci_high":0.3928163538164383,"ci_low":0.20950079815737055,"estimate":0.2945678778803904,"me |
| CUSL | {"bias":0.007829493516947172,"ci_high":0.6146686228426843,"ci_low":0.459954983396185,"estimate":0.5620387600003861,"mean |

## Bootstrap: Weights

| construct | indicator | summary |
| --- | --- | --- |
| COMP | comp_1 | {"bias":0.006803096002987896,"ci_high":0.6163796745386648,"ci_low":0.4629426939999197,"estimate":0.5361266541767651,"mea |
| COMP | comp_2 | {"bias":-0.006254819604437634,"ci_high":0.4064055514176544,"ci_low":0.2931695056694726,"estimate":0.34038658727294974,"m |
| COMP | comp_3 | {"bias":-0.0028011741082814567,"ci_high":0.3839138871966965,"ci_low":0.26186048912568805,"estimate":0.3282266021234689," |
| LIKE | like_1 | {"bias":0.000091749683720721,"ci_high":0.45672858590845106,"ci_low":0.37732880794632495,"estimate":0.418423277867762,"me |
| LIKE | like_2 | {"bias":0.0009967527882403515,"ci_high":0.4126464527233282,"ci_low":0.3384575681199176,"estimate":0.3778578872676509,"me |
| LIKE | like_3 | {"bias":-0.001996792629551658,"ci_high":0.4012104474124142,"ci_low":0.3234378099147977,"estimate":0.35970286082455843,"m |
| CUSA | cusa | {"bias":-1.3322676295501878e-15,"ci_high":1.0000000000000049,"ci_low":0.9999999999999988,"estimate":1.000000000000001,"m |
| CUSL | cusl_1 | {"bias":0.0007143447295139271,"ci_high":0.3980722504386162,"ci_low":0.33891914832791487,"estimate":0.3686665067174482,"m |
| CUSL | cusl_2 | {"bias":0.0012282042439470953,"ci_high":0.44875857194213264,"ci_low":0.39401133454934906,"estimate":0.42021128754988846, |
| CUSL | cusl_3 | {"bias":-0.0004406702453118028,"ci_high":0.3933928425441933,"ci_low":0.333356298519021,"estimate":0.3648873725493323,"me |

## Blindfold: Summary

| Field | Value |
| --- | --- |
| omission_distance | 7 |

## Blindfold: Constructs

| construct | q2 |
| --- | --- |
| COMP | 0.355 |
| LIKE | 0.467 |
| CUSA | 0.000 |
| CUSL | 0.478 |

## Blindfold: Indicators

| construct | indicator | q2 | sse | sso |
| --- | --- | --- | --- | --- |
| COMP | comp_1 | 0.280 | 508.606 | 706.439 |
| COMP | comp_2 | 0.367 | 411.619 | 650.035 |
| COMP | comp_3 | 0.418 | 425.860 | 731.209 |
| LIKE | like_1 | 0.471 | 435.557 | 823.555 |
| LIKE | like_2 | 0.489 | 599.789 | 1174.500 |
| LIKE | like_3 | 0.443 | 670.948 | 1203.858 |
| CUSA | cusa | 0.000 | 472.525 | 472.525 |
| CUSL | cusl_1 | 0.410 | 460.741 | 780.323 |
| CUSL | cusl_2 | 0.567 | 447.985 | 1034.012 |
| CUSL | cusl_3 | 0.436 | 526.494 | 933.472 |

## Blindfold: Redundancy

| construct | q2 |
| --- | --- |
| CUSA | 0.283 |
| CUSL | 0.419 |

## Blindfold: Redundancy Indicators

| construct | indicator | q2 | sse | sso |
| --- | --- | --- | --- | --- |
| CUSA | cusa | 0.283 | 338.885 | 472.525 |
| CUSL | cusl_1 | 0.378 | 485.285 | 780.323 |
| CUSL | cusl_2 | 0.493 | 524.455 | 1034.012 |
| CUSL | cusl_3 | 0.373 | 585.738 | 933.472 |

## Predict: Summary

| Field | Value |
| --- | --- |
| folds | 10 |
| repetitions | 5 |

## Predict: Indicators

| construct | indicator | lm_mae | lm_rmse | mae | q2_predict | rmse |
| --- | --- | --- | --- | --- | --- | --- |
| CUSA | cusa | 0.777 | 0.991 | 0.775 | 0.284 | 0.994 |
| CUSL | cusl_1 | 0.882 | 1.201 | 0.881 | 0.378 | 1.191 |
| CUSL | cusl_2 | 0.931 | 1.259 | 0.921 | 0.491 | 1.240 |
| CUSL | cusl_3 | 0.970 | 1.334 | 0.959 | 0.368 | 1.313 |

## Cvpat: Summary

| Field | Value |
| --- | --- |
| benchmark_loss | 0.3619 |
| df | 343 |
| difference | 0.0075 |
| folds | 10 |
| model_loss | 0.3544 |
| p_value | 0.0049 |
| repetitions | 3 |
| t | 2.5952 |

## Cvpat: Constructs

| benchmark_loss | construct | difference | model_loss |
| --- | --- | --- | --- |
| 0.244 | CUSA | -0.002 | 0.246 |
| 0.401 | CUSL | 0.011 | 0.390 |

## Cvpat Compare: Summary

| Field | Value |
| --- | --- |
| aic_a | 626.7639 |
| aic_b | 653.4177 |
| akaike_weight_a | 1 |
| akaike_weight_b | 0 |
| bic_a | 642.1265 |
| bic_b | 668.7802 |
| df | 343 |
| difference | -0.0285 |
| folds | 5 |
| indicators_a | 4 |
| indicators_b | 4 |
| model_a_loss | 0.3538 |
| model_b_loss | 0.3823 |
| n | 344 |
| p_value | 0.0011 |
| preferred_aic | A |
| preferred_bic | A |
| preferred_cvpat | A |
| repetitions | 2 |
| t | -3.2843 |

## Ipma: Summary

| Field | Value |
| --- | --- |
| performance_scale | theoretical scale [1, 5] (0-100) |
| target | CUSL |

## Ipma: Indicators

| construct | importance | indicator | performance |
| --- | --- | --- | --- |
| COMP | 0.091 | comp_1 | 91.206 |
| COMP | 0.091 | comp_2 | 100.000 |
| COMP | 0.091 | comp_3 | 100.000 |
| LIKE | 0.556 | like_1 | 89.608 |
| LIKE | 0.556 | like_2 | 81.250 |
| LIKE | 0.556 | like_3 | 86.991 |
| CUSA | 0.504 | cusa | 100.000 |

## Ipma: Points

| construct | importance | performance |
| --- | --- | --- |
| COMP | 0.091 | 97.069 |
| LIKE | 0.556 | 85.950 |
| CUSA | 0.504 | 100.000 |

## Mga: Summary

| Field | Value |
| --- | --- |
| group_a | 1 |
| group_b | 2 |
| n_a | 125 |
| n_b | 219 |

## Mga: Paths

| coefficient_a | coefficient_b | difference | from | p_parametric | p_permutation | se_pooled | t | to |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0.224 | 0.131 | 0.093 | COMP | 0.458 | 0.581 | 0.126 | 0.743 | CUSA |
| 0.358 | 0.460 | -0.102 | LIKE | 0.417 | 0.516 | 0.126 | -0.813 | CUSA |
| 0.133 | -0.051 | 0.184 | COMP | 0.054 | 0.065 | 0.095 | 1.936 | CUSL |
| 0.206 | 0.419 | -0.213 | LIKE | 0.034 | 0.097 | 0.100 | -2.130 | CUSL |
| 0.599 | 0.440 | 0.159 | CUSA | 0.061 | 0.065 | 0.085 | 1.878 | CUSL |

## Mga Bootstrap: Summary

| Field | Value |
| --- | --- |
| group_a | 1 |
| group_b | 2 |
| level | 0.95 |
| n_a | 125 |
| n_b | 219 |
| samples | 25 |
| successful | 25 |

## Mga Bootstrap: Paths

| coefficient_a | coefficient_b | difference | from | p_bootstrap | to |
| --- | --- | --- | --- | --- | --- |
| 0.224 | 0.131 | {"bias":-0.018649059374214863,"ci_high":0.27405234464205463,"ci_low":-0.1766143677475724,"estimate":0.09323810505709568, | COMP | 0.615 | CUSA |
| 0.358 | 0.460 | {"bias":0.01433405909370758,"ci_high":0.22679520221741928,"ci_low":-0.28859045753749446,"estimate":-0.10212533644942356, | LIKE | 0.615 | CUSA |
| 0.133 | -0.051 | {"bias":-0.004726352174386411,"ci_high":0.5354183817932638,"ci_low":0.004401057291163135,"estimate":0.1840515658538999," | COMP | 0.154 | CUSL |
| 0.206 | 0.419 | {"bias":-0.021570630987993028,"ci_high":-0.0415544791678385,"ci_low":-0.3082295755597675,"estimate":-0.21258058929145104 | LIKE | 0.077 | CUSL |
| 0.599 | 0.440 | {"bias":0.019562567239578776,"ci_high":0.2403662829835022,"ci_low":-0.020221830626998283,"estimate":0.15872086669609853, | CUSA | 0.154 | CUSL |

## Plsc: Summary

| Field | Value |
| --- | --- |
| admissible | true |
| construct_names | COMP, LIKE, CUSA, CUSL |
| r2 | 0, 0, 0.3363, 0.7053 |
| reliabilities | 0.8319, 0.8361, 1, 0.839 |

## Plsc: Correlations

| # | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- |
| 1 | 1.000 | 0.774 | 0.478 | 0.538 |
| 2 | 0.774 | 1.000 | 0.578 | 0.734 |
| 3 | 0.478 | 0.578 | 1.000 | 0.752 |
| 4 | 0.538 | 0.734 | 0.752 | 1.000 |

## Plsc: Loadings

| # | C1 | C2 | C3 |
| --- | --- | --- | --- |
| 1 | 0.873 | 0.554 | 0.534 |
| 2 | 0.782 | 0.706 | 0.672 |
| 3 | 1.000 |  |  |
| 4 | 0.694 | 0.791 | 0.687 |

## Plsc: Path Matrix

| # | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- |
| 1 | 0.000 | 0.000 | 0.076 | -0.111 |
| 2 | 0.000 | 0.000 | 0.519 | 0.532 |
| 3 | 0.000 | 0.000 | 0.000 | 0.498 |
| 4 | 0.000 | 0.000 | 0.000 | 0.000 |

## Plsc Bootstrap: Summary

| Field | Value |
| --- | --- |
| admissible_original | true |
| admissible_share | 0.975 |
| level | 0.95 |
| samples | 40 |
| successful | 39 |

## Plsc Bootstrap: Loadings

| construct | indicator | summary |
| --- | --- | --- |
| COMP | comp_1 | {"bias":0.02375672249906935,"ci_high":0.9904569785329392,"ci_low":0.7618967006632357,"estimate":0.8727370922469145,"mean |
| COMP | comp_2 | {"bias":-0.015779520804932834,"ci_high":0.6946255738337915,"ci_low":0.48554248042911535,"estimate":0.5541004128447962,"m |
| COMP | comp_3 | {"bias":0.00954134361736314,"ci_high":0.6170057904239473,"ci_low":0.4119743507638398,"estimate":0.5343057057574954,"mean |
| LIKE | like_1 | {"bias":0.004491848214829286,"ci_high":0.867826155782595,"ci_low":0.7230162811017439,"estimate":0.7821868107619704,"mean |
| LIKE | like_2 | {"bias":0.0013891383916124769,"ci_high":0.8284679209334647,"ci_low":0.6445392276984124,"estimate":0.7063551943602598,"me |
| LIKE | like_3 | {"bias":0.001904709025253748,"ci_high":0.7587327485830314,"ci_low":0.5791984418171758,"estimate":0.6724167808351172,"mea |
| CUSA | cusa | {"bias":1.5543122344752194e-15,"ci_high":1.0000000000000018,"ci_low":0.9999999999999952,"estimate":0.9999999999999988,"m |
| CUSL | cusl_1 | {"bias":0.007146718562506926,"ci_high":0.7447048556647496,"ci_low":0.6075517397999626,"estimate":0.6941247519711748,"mea |
| CUSL | cusl_2 | {"bias":-0.005114149296087889,"ci_high":0.8610246414922724,"ci_low":0.7381784849915296,"estimate":0.7911731888614492,"me |
| CUSL | cusl_3 | {"bias":-0.006712909062973171,"ci_high":0.7739275235791152,"ci_low":0.6322198716597202,"estimate":0.6870094037653784,"me |

## Plsc Bootstrap: Paths

| from | summary | to |
| --- | --- | --- |
| COMP | {"bias":0.003949016749387593,"ci_high":0.21019458649654288,"ci_low":-0.0797542558983137,"estimate":0.07572592182813048," | CUSA |
| LIKE | {"bias":0.0009680220480570156,"ci_high":0.6676225180434711,"ci_low":0.35930974042409985,"estimate":0.5193351283867886,"m | CUSA |
| COMP | {"bias":-0.007641187117727807,"ci_high":0.10294991841409187,"ci_low":-0.34063835851498525,"estimate":-0.1113493695483285 | CUSL |
| LIKE | {"bias":0.02347362246418971,"ci_high":0.7141081880401704,"ci_low":0.36372702536812895,"estimate":0.5320382257109171,"mea | CUSL |
| CUSA | {"bias":-0.008823000472553355,"ci_high":0.5934563167644784,"ci_low":0.4126597312869844,"estimate":0.4981287151468479,"me | CUSL |

## Plsc Bootstrap: Reliabilities

| construct | summary |
| --- | --- |
| COMP | {"bias":0.016463828978708905,"ci_high":0.8895303127263453,"ci_low":0.776796961490145,"estimate":0.8318793120730344,"mean |
| LIKE | {"bias":0.003611994231421445,"ci_high":0.8654183551847758,"ci_low":0.7835983679086354,"estimate":0.8360572903982849,"mea |
| CUSA | {"bias":0.0,"ci_high":1.0,"ci_low":1.0,"estimate":1.0,"mean":1.0,"p":1.0,"se":0.0,"t":0.0} |
| CUSL | {"bias":-0.0005947671167111368,"ci_high":0.8709110544653081,"ci_low":0.8027989176141164,"estimate":0.8390415081583812,"m |

## Nca: Summary

| Field | Value |
| --- | --- |
| cause | comp_1 |
| ceiling_type | cr-lp |
| effect_size | 0 |
| outcome | cusl_1 |
| p_value | 1 |

## Regression: Summary

| Field | Value |
| --- | --- |
| adjusted_r2 | 0.3106 |
| n | 344 |
| outcome | cusl_1 |
| r2 | 0.3146 |

## Regression: Coefficients

| estimate | name | p | se | t |
| --- | --- | --- | --- | --- |
| 2.297 | (Intercept) | 0.000 | 0.246 | 9.343 |
| 0.194 | comp_1 | 0.001 | 0.058 | 3.340 |
| 0.421 | like_1 | 0.000 | 0.054 | 7.832 |

## Regression Bootstrap: Summary

| Field | Value |
| --- | --- |
| adjusted_r2 | 0.3106 |
| level | 0.95 |
| n | 344 |
| outcome | cusl_1 |
| predictors | comp_1, like_1 |
| r2 | 0.3146 |
| samples | 100 |
| successful | 100 |

## Regression Bootstrap: Coefficients

| ci_high | ci_low | estimate | name | p | se |
| --- | --- | --- | --- | --- | --- |
| 2.871 | 1.855 | 2.297 | (Intercept) | 0.000 | 0.248 |
| 0.335 | 0.016 | 0.194 | comp_1 | 0.011 | 0.075 |
| 0.538 | 0.274 | 0.421 | like_1 | 0.000 | 0.071 |

## Pca: Summary

| Field | Value |
| --- | --- |
| communalities | 0.2057, 0.0276, 0.5591, 0.5797, 0.6098, 0.6304, 0.5146, 0.4854, 0.6046, 0.7486, 0.6191, 0.6318, 0.5336, 0.5046, 0.5636, 0.4938, 0.609, 0.6945, 0.3942, 0.2088, 0.4865, 0.512, 0.5455, 0.4376, 0.2927, 0.4475, 0.3602, 0.7117, 0.487, 0.3947, 0.5523, 0.5387, 0.5861, 0.6491, 0.4859, 0.4006, 0.6561, 0.8803, 0.6158, 0.4747, 0.5595, 0.6275 |
| cumulative_variance | 0.4182, 0.4738, 0.5219 |
| eigenvalues | 17.565, 2.3347, 2.0205 |
| explained_variance | 0.4182, 0.0556, 0.0481 |

## Pca: Loadings

_Showing first 30 of 42 columns._

| # | C1 | C2 | C3 | C4 | C5 | C6 | C7 | C8 | C9 | C10 | C11 | C12 | C13 | C14 | C15 | C16 | C17 | C18 | C19 | C20 | C21 | C22 | C23 | C24 | C25 | C26 | C27 | C28 | C29 | C30 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | -0.168 | 0.002 | 0.747 | 0.630 | 0.652 | 0.766 | 0.678 | 0.680 | 0.610 | 0.596 | 0.482 | 0.598 | 0.613 | 0.453 | 0.656 | 0.507 | 0.684 | 0.700 | 0.590 | 0.398 | 0.692 | 0.686 | 0.735 | 0.588 | 0.487 | 0.593 | 0.554 | 0.694 | 0.672 | 0.574 |
| 2 | 0.383 | 0.086 | 0.039 | -0.349 | -0.342 | 0.208 | 0.231 | 0.141 | 0.431 | 0.577 | 0.548 | 0.503 | -0.096 | -0.066 | 0.002 | 0.074 | 0.033 | -0.094 | -0.191 | 0.141 | -0.090 | -0.198 | -0.069 | -0.269 | -0.218 | -0.203 | -0.140 | -0.328 | -0.170 | 0.180 |
| 3 | 0.175 | -0.142 | 0.004 | -0.246 | -0.259 | -0.003 | -0.039 | -0.057 | -0.216 | -0.246 | -0.294 | -0.146 | 0.386 | 0.543 | 0.365 | 0.481 | 0.375 | 0.442 | -0.097 | 0.174 | 0.008 | -0.039 | -0.006 | -0.139 | -0.091 | -0.235 | -0.185 | -0.349 | -0.085 | 0.182 |

## Micom: Summary

| Field | Value |
| --- | --- |
| alpha | 0.05 |
| configural_note | Configural invariance requires identical indicators, scaling and algorithm settings in both groups. |
| group_a | 2 |
| group_a_size | 219 |
| group_b | 1 |
| group_b_size | 125 |
| group_column | servicetype |
| permutations | 100 |

## Micom: Constructs

| compositional_invariance | construct | correlation | correlation_quantile | mean_ci_high | mean_ci_low | mean_difference | mean_invariance | variance_ci_high | variance_ci_low | variance_difference | variance_invariance |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| true | COMP | 0.993 | 0.988 | 0.175 | -0.246 | -0.059 | true | 0.170 | -0.202 | -0.116 | true |
| true | LIKE | 1.000 | 0.997 | 0.176 | -0.189 | 0.054 | true | 0.210 | -0.204 | -0.028 | true |
| true | CUSA | 1.000 | 1.000 | 0.293 | -0.198 | 0.097 | true | 0.306 | -0.303 | -0.240 | true |
| true | CUSL | 1.000 | 0.998 | 0.240 | -0.191 | 0.061 | true | 0.323 | -0.314 | -0.013 | true |

## Moderation: Summary

| Field | Value |
| --- | --- |
| f2 | 0.0127 |
| from | COMP |
| interaction_coefficient | -0.076 |
| moderator | CUSA |
| r2_base | 0.562 |
| r2_interaction | 0.5675 |
| to | CUSL |

## Moderation: Slopes

| moderator_value | slope |
| --- | --- |
| -1.000 | 0.079 |
| 0.000 | 0.003 |
| 1.000 | -0.073 |

## Mediation: Summary

| Field | Value |
| --- | --- |
| from | COMP |
| level | 0.95 |
| mediators | CUSA |
| samples | 100 |
| successful | 100 |
| to | CUSL |

## Mediation: Direct

| Field | Value |
| --- | --- |
| bias | 0.0045 |
| ci_high | 0.1311 |
| ci_low | -0.1151 |
| estimate | 0.0092 |
| mean | 0.0137 |
| p | 0.8821 |
| se | 0.0617 |
| t | 0.1486 |

## Mediation: Specific Indirect

| a_path | b_path | estimate | from | mediator | proportion_of_total | summary | to |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0.162 | 0.504 | 0.082 | COMP | CUSA | 0.899 | {"bias":0.001576239331419385,"ci_high":0.13128970933625198,"ci_low":0.0217272494414613,"estimate":0.08174938321557725,"m | CUSL |

## Mediation: Total

| Field | Value |
| --- | --- |
| bias | 0.0061 |
| ci_high | 0.2037 |
| ci_low | -0.0601 |
| estimate | 0.0909 |
| mean | 0.097 |
| p | 0.1777 |
| se | 0.067 |
| t | 1.3574 |

## Mediation: Total Indirect

| Field | Value |
| --- | --- |
| bias | 0.0016 |
| ci_high | 0.1313 |
| ci_low | 0.0217 |
| estimate | 0.0817 |
| mean | 0.0833 |
| p | 0.0075 |
| se | 0.0299 |
| t | 2.7318 |

## Cta: Summary

| Field | Value |
| --- | --- |
| alpha | 0.05 |
| level | 0.95 |
| samples | 60 |
| successful | 60 |

## Cta: Constructs

| construct | tetrads | verdict |
| --- | --- | --- |
| COMP |  | inconclusive |
| LIKE |  | inconclusive |
| CUSA |  | inconclusive |
| CUSL |  | inconclusive |

## Fimix: Summary

| Field | Value |
| --- | --- |
| aic | 1497.1202 |
| best_repetition | 1 |
| bic | 1570.0924 |
| caic | 1589.0924 |
| construct_names | COMP, LIKE, CUSA, CUSL |
| converged | true |
| endogenous | CUSA, CUSL |
| entropy | 0.4756 |
| hq | 1526.1842 |
| iterations | 74 |
| log_likelihood | -729.5601 |
| parameters | 19 |
| repetitions | 1 |
| segments | 2 |

## Fimix: Classes

| class | path_matrix | proportion | r2 | residual_variances | size |
| --- | --- | --- | --- | --- | --- |
| 1 | [[0.0,0.0,0.24726493799355304,-0.06974538033624508],[0.0,0.0,0.5990418407616809, | 0.293 | 0.000, 0.000, 0.444, 0.574 | 0.000, 0.000, 0.802, 0.613 | 100.812 |
| 2 | [[0.0,0.0,0.09309478401010444,0.0662236216744061],[0.0,0.0,0.3011862186020229,0. | 0.707 | 0.000, 0.000, 0.223, 0.536 | 0.000, 0.000, 0.450, 0.198 | 243.188 |

## Fimix Selection: Summary

| Field | Value |
| --- | --- |
| best_aic_segments | 3 |
| best_bic_segments | 2 |

## Fimix Selection: Candidates

| aic | best_repetition | bic | caic | classes | construct_names | converged | endogenous | entropy | hq | iterations | log_likelihood | parameters | repetitions | segments |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1564.405 | 1 | 1598.970 | 1607.970 | [{"class":1,"path_matrix":[[0.0,0.0,0.16205122490960877,0.00917454313384214],[0. | COMP, LIKE, CUSA, CUSL | true | CUSA, CUSL | 1.000 | 1578.172 | 2 | -773.202 | 9 | 1 | 1 |
| 1497.120 | 1 | 1570.092 | 1589.092 | [{"class":1,"path_matrix":[[0.0,0.0,0.24726493799355304,-0.06974538033624508],[0 | COMP, LIKE, CUSA, CUSL | true | CUSA, CUSL | 0.476 | 1526.184 | 74 | -729.560 | 19 | 1 | 2 |
| 1483.414 | 1 | 1594.793 | 1623.793 | [{"class":1,"path_matrix":[[0.0,0.0,0.24255206811320568,-0.013544142696711505],[ | COMP, LIKE, CUSA, CUSL | true | CUSA, CUSL | 0.470 | 1527.775 | 93 | -712.707 | 29 | 1 | 3 |

## Process: Summary

| Field | Value |
| --- | --- |
| bootstrap_samples | 100 |
| controls |  |
| level | 0.95 |
| mediators | cusa |
| metric | unstandardized |
| n | 344 |
| outcome | cusl_1 |
| predictors | comp_1, like_1 |
| successful | 100 |

## Process: Indirect Effects

| a_path | b_path | ci_high | ci_low | estimate | mediator | outcome | p | predictor | se |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0.206 | 0.423 | 0.143 | 0.042 | 0.087 | cusa | cusl_1 | 0.001 | comp_1 | 0.026 |
| 0.275 | 0.423 | 0.190 | 0.058 | 0.116 | cusa | cusl_1 | 0.001 | like_1 | 0.034 |

## Process: Mediator Equations

| adjusted_r2 | coefficients | outcome | predictors | r2 |
| --- | --- | --- | --- | --- |
| 0.298 | [{"estimate":3.220888843063061,"name":"(Intercept)","p":0.0,"se":0.1929722087102 | cusa | comp_1, like_1 | 0.302 |

## Process: Outcome Equation

| Field | Value |
| --- | --- |
| adjusted_r2 | 0.3848 |
| outcome | cusl_1 |
| r2 | 0.3902 |

## Process: Total Effect

| Field | Value |
| --- | --- |
| adjusted_r2 | 0.3106 |
| outcome | cusl_1 |
| r2 | 0.3146 |

## Copula Regression: Summary

| Field | Value |
| --- | --- |
| copula_terms | GC_comp_1 |
| endogenous | comp_1 |
| level | 0.95 |
| outcome | cusl_1 |
| predictors | comp_1, like_1 |
| samples | 60 |
| successful | 60 |

## Copula Regression: Augmented

| Field | Value |
| --- | --- |
| adjusted_r2 | 0.3132 |
| n | 344 |
| outcome | cusl_1 |
| r2 | 0.3192 |

## Copula Regression: Baseline

| Field | Value |
| --- | --- |
| adjusted_r2 | 0.3106 |
| n | 344 |
| outcome | cusl_1 |
| r2 | 0.3146 |

## Copula Regression: Bootstrap

| ci_high | ci_low | estimate | name | p | se |
| --- | --- | --- | --- | --- | --- |
| 22.802 | 4.812 | 10.703 | (Intercept) | 0.056 | 5.492 |
| -0.424 | -4.169 | -1.611 | comp_1 | 0.179 | 1.184 |
| 0.531 | 0.296 | 0.422 | like_1 | 0.000 | 0.070 |
| 6.543 | 0.910 | 2.758 | GC_comp_1 | 0.121 | 1.755 |

## Copula Pls: Summary

| Field | Value |
| --- | --- |
| construct_names | COMP, LIKE, CUSA, CUSL, GC_COMP_to_CUSA |
| level | 0.95 |
| r2 | 0, 0, 0.3143, 0.562, 0 |
| samples | 30 |
| successful | 30 |

## Copula Pls: Effects

| copula_coefficient | copula_construct | endogenous_predictor_normality_cvm | from | path_with_copula | path_without_copula | to |
| --- | --- | --- | --- | --- | --- | --- |
| {"bias":-0.23093087203444673,"ci_high":1.9859216177248031,"ci_low":0.881839051126178,"estimate":1.268361397544043,"mean" | GC_COMP_to_CUSA | 0.242 | COMP | {"bias":0.23478620857541377,"ci_high":-0.5853876813702281,"ci_low":-1.8551984349644923,"estimate":-1.0954882109654849,"m | {"bias":0.007073086686936542,"ci_high":0.24545180564852828,"ci_low":0.054993712640974246,"estimate":0.16205122490905205, | CUSA |

## Copula Pls: Path Matrix

| # | C1 | C2 | C3 | C4 | C5 |
| --- | --- | --- | --- | --- | --- |
| 1 | 0.000 | 0.000 | -1.095 | 0.009 | 0.000 |
| 2 | 0.000 | 0.000 | 0.419 | 0.342 | 0.000 |
| 3 | 0.000 | 0.000 | 0.000 | 0.504 | 0.000 |
| 4 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 |
| 5 | 0.000 | 0.000 | 1.268 | 0.000 | 0.000 |

## Ordpls: Summary

| Field | Value |
| --- | --- |
| construct_names | COMP, LIKE, CUSA, CUSL |
| converged | true |
| indicator_names | comp_1, comp_2, comp_3, like_1, like_2, like_3, cusa, cusl_1, cusl_2, cusl_3 |
| iterations | 5 |
| r2 | 0, 0, 0.2758, 0.5586 |
| srmr | 0.0756 |

## Ordpls: Cross Loadings

| # | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- |
| 1 | 0.858 | 0.602 | 0.457 | 0.443 |
| 2 | 0.798 | 0.460 | 0.271 | 0.269 |
| 3 | 0.814 | 0.536 | 0.268 | 0.280 |
| 4 | 0.599 | 0.882 | 0.495 | 0.574 |
| 5 | 0.528 | 0.880 | 0.415 | 0.539 |
| 6 | 0.589 | 0.847 | 0.418 | 0.498 |
| 7 | 0.427 | 0.511 | 1.000 | 0.675 |
| 8 | 0.410 | 0.567 | 0.511 | 0.832 |
| 9 | 0.367 | 0.565 | 0.654 | 0.911 |
| 10 | 0.321 | 0.468 | 0.576 | 0.843 |

## Ordpls: F2

| f2 | from | to |
| --- | --- | --- |
| 0.020 | COMP | CUSA |
| 0.129 | LIKE | CUSA |
| 0.003 | COMP | CUSL |
| 0.182 | LIKE | CUSL |
| 0.397 | CUSA | CUSL |

## Ordpls: Fornell Larcker

| # | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- |
| 1 | 0.823 | 0.658 | 0.427 | 0.423 |
| 2 | 0.658 | 0.870 | 0.511 | 0.619 |
| 3 | 0.427 | 0.511 | 1.000 | 0.675 |
| 4 | 0.423 | 0.619 | 0.675 | 0.863 |

## Ordpls: Htmt

| # | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- |
| 1 | 1.000 | 0.794 | 0.000 | 0.498 |
| 2 | 0.794 | 1.000 | 0.000 | 0.739 |
| 3 | 0.000 | 0.000 | 1.000 | 0.000 |
| 4 | 0.498 | 0.739 | 0.000 | 1.000 |

## Ordpls: Inner Vif

| # | C1 | C2 | C3 |
| --- | --- | --- | --- |
| 1 |  |  |  |
| 2 |  |  |  |
| 3 | 1.763 | 1.763 |  |
| 4 | 1.798 | 1.991 | 1.381 |

## Ordpls: Loadings

| # | C1 | C2 | C3 |
| --- | --- | --- | --- |
| 1 | 0.858 | 0.798 | 0.814 |
| 2 | 0.882 | 0.880 | 0.847 |
| 3 | 1.000 |  |  |
| 4 | 0.832 | 0.911 | 0.843 |

## Ordpls: Metrics

| alpha | ave | mode | name | rho_a | rho_c |
| --- | --- | --- | --- | --- | --- |
| 0.775 | 0.678 | a | COMP | 0.839 | 0.863 |
| 0.840 | 0.757 | a | LIKE | 0.845 | 0.903 |
| 1.000 | 1.000 | a | CUSA | 1.000 | 1.000 |
| 0.828 | 0.745 | a | CUSL | 0.837 | 0.897 |

## Ordpls: Outer Vif

| # | C1 | C2 | C3 |
| --- | --- | --- | --- |
| 1 | 1.368 | 1.860 | 1.922 |
| 2 | 1.996 | 2.139 | 1.859 |
| 3 | 1.000 |  |  |
| 4 | 1.766 | 2.404 | 1.896 |

## Ordpls: Path Matrix

| # | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- |
| 1 | 0.000 | 0.000 | 0.160 | -0.050 |
| 2 | 0.000 | 0.000 | 0.406 | 0.400 |
| 3 | 0.000 | 0.000 | 0.000 | 0.492 |
| 4 | 0.000 | 0.000 | 0.000 | 0.000 |

## Ordpls: Total Effects

| # | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- |
| 1 | 0.000 | 0.000 | 0.160 | 0.028 |
| 2 | 0.000 | 0.000 | 0.406 | 0.600 |
| 3 | 0.000 | 0.000 | 0.000 | 0.492 |
| 4 | 0.000 | 0.000 | 0.000 | 0.000 |

## Ordpls: Weights

| # | C1 | C2 | C3 |
| --- | --- | --- | --- |
| 1 | 0.546 | 0.327 | 0.333 |
| 2 | 0.417 | 0.374 | 0.358 |
| 3 | 1.000 |  |  |
| 4 | 0.367 | 0.425 | 0.364 |

## Gsca: Summary

| Field | Value |
| --- | --- |
| construct_names | COMP, LIKE, CUSA, CUSL |
| converged | true |
| fit | 0.7011 |
| indicator_names | comp_1, comp_2, comp_3, like_1, like_2, like_3, cusa, cusl_1, cusl_2, cusl_3 |
| iterations | 11 |
| r2 | 0, 0, 0.2886, 0.5626 |

## Gsca: Htmt

| # | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- |
| 1 | 1.000 | 0.780 | 0.000 | 0.532 |
| 2 | 0.780 | 1.000 | 0.000 | 0.737 |
| 3 | 0.000 | 0.000 | 1.000 | 0.000 |
| 4 | 0.532 | 0.737 | 0.000 | 1.000 |

## Gsca: Loadings

| # | C1 | C2 | C3 |
| --- | --- | --- | --- |
| 1 | 0.778 | 0.848 | 0.866 |
| 2 | 0.878 | 0.871 | 0.844 |
| 3 | 1.000 |  |  |
| 4 | 0.831 | 0.920 | 0.841 |

## Gsca: Metrics

| alpha | ave | mode | name | rho_a | rho_c |
| --- | --- | --- | --- | --- | --- |
| 0.776 | 0.692 | a | COMP | 0.778 | 0.871 |
| 0.831 | 0.747 | a | LIKE | 0.835 | 0.899 |
| 1.000 | 1.000 | a | CUSA | 1.000 | 1.000 |
| 0.831 | 0.748 | a | CUSL | 0.845 | 0.899 |

## Gsca: Path Matrix

| # | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- |
| 1 | 0.000 | 0.000 | 0.126 | 0.001 |
| 2 | 0.000 | 0.000 | 0.449 | 0.347 |
| 3 | 0.000 | 0.000 | 0.000 | 0.506 |
| 4 | 0.000 | 0.000 | 0.000 | 0.000 |

## Gsca: Total Effects

| # | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- |
| 1 | 0.000 | 0.000 | 0.126 | 0.065 |
| 2 | 0.000 | 0.000 | 0.449 | 0.574 |
| 3 | 0.000 | 0.000 | 0.000 | 0.506 |
| 4 | 0.000 | 0.000 | 0.000 | 0.000 |

## Gsca: Weights

| # | C1 | C2 | C3 |
| --- | --- | --- | --- |
| 1 | 0.385 | 0.407 | 0.409 |
| 2 | 0.414 | 0.380 | 0.362 |
| 3 | 1.000 |  |  |
| 4 | 0.363 | 0.433 | 0.357 |

## Gsca Bootstrap: Summary

| Field | Value |
| --- | --- |
| level | 0.95 |
| samples | 20 |
| successful | 20 |

## Gsca Bootstrap: Loadings

| construct | indicator | summary |
| --- | --- | --- |
| COMP | comp_1 | {"bias":-0.002881454101695713,"ci_high":0.8217134985040352,"ci_low":0.6869186780850406,"estimate":0.7784872974480173,"me |
| COMP | comp_2 | {"bias":-0.0006687010173506147,"ci_high":0.869261178346421,"ci_low":0.8238987804497278,"estimate":0.8484653609547443,"me |
| COMP | comp_3 | {"bias":-0.0007859704110281251,"ci_high":0.8868243402125325,"ci_low":0.840589456250688,"estimate":0.8659314876111571,"me |
| LIKE | like_1 | {"bias":-0.0011732198131714222,"ci_high":0.8976347533320971,"ci_low":0.8357324581356639,"estimate":0.8778383958043436,"m |
| LIKE | like_2 | {"bias":-0.00418623876239832,"ci_high":0.8972814030336341,"ci_low":0.8464331008323354,"estimate":0.8710363254869299,"mea |
| LIKE | like_3 | {"bias":-0.0027347503971686393,"ci_high":0.8805800577359848,"ci_low":0.7983708356882636,"estimate":0.8439164971696715,"m |
| CUSA | cusa | {"bias":6.661338147750939e-16,"ci_high":1.000000000000003,"ci_low":0.9999999999999972,"estimate":1.0,"mean":1.0000000000 |
| CUSL | cusl_1 | {"bias":0.002672336900372607,"ci_high":0.8520646793571345,"ci_low":0.7713012592295861,"estimate":0.8312951520231671,"mea |
| CUSL | cusl_2 | {"bias":-0.002514290453029755,"ci_high":0.94302173028022,"ci_low":0.8887813953635428,"estimate":0.920431537493256,"mean" |
| CUSL | cusl_3 | {"bias":-0.0034738611733459157,"ci_high":0.873572380183988,"ci_low":0.8105869180098553,"estimate":0.8405909340201605,"me |

## Gsca Bootstrap: Paths

| from | summary | to |
| --- | --- | --- |
| COMP | {"bias":-0.0030220657546758956,"ci_high":0.23769017017968683,"ci_low":0.02628490042312337,"estimate":0.12603762457107792 | CUSA |
| LIKE | {"bias":0.005188604378181971,"ci_high":0.5123831629768006,"ci_low":0.3050582431187569,"estimate":0.449405934556157,"mean | CUSA |
| COMP | {"bias":-0.009216235525651505,"ci_high":0.08698308928529921,"ci_low":-0.1029428579667796,"estimate":0.001263298147668387 | CUSL |
| LIKE | {"bias":0.02474091094024772,"ci_high":0.4564367353682971,"ci_low":0.26197510913943023,"estimate":0.3466988161876879,"mea | CUSL |
| CUSA | {"bias":-0.00649926044584026,"ci_high":0.5734392583680813,"ci_low":0.4499923100952558,"estimate":0.5059838874708658,"mea | CUSL |

## Gsca Bootstrap: Weights

| construct | indicator | summary |
| --- | --- | --- |
| COMP | comp_1 | {"bias":0.00025890057760757923,"ci_high":0.4041036299241445,"ci_low":0.35148690029989377,"estimate":0.38535131579864174, |
| COMP | comp_2 | {"bias":-0.00036047138299760695,"ci_high":0.43101470285938753,"ci_low":0.3914955447207549,"estimate":0.4074979660322848, |
| COMP | comp_3 | {"bias":0.001828365906803131,"ci_high":0.4216892256468565,"ci_low":0.3759605080990516,"estimate":0.4091097180624183,"mea |
| LIKE | like_1 | {"bias":0.001228746311001061,"ci_high":0.45538325532239554,"ci_low":0.3945720841845301,"estimate":0.4142782552985115,"me |
| LIKE | like_2 | {"bias":0.0009494103922008112,"ci_high":0.4080153265671396,"ci_low":0.3252379769549224,"estimate":0.3801319841297254,"me |
| LIKE | like_3 | {"bias":0.000856482559912275,"ci_high":0.4049020802071035,"ci_low":0.3319474731629083,"estimate":0.36167307466956133,"me |
| CUSA | cusa | {"bias":0.0,"ci_high":1.0000000000000036,"ci_low":0.9999999999999976,"estimate":1.0,"mean":1.0,"p":0.0,"se":1.9582309439 |
| CUSL | cusl_1 | {"bias":0.00843002191924469,"ci_high":0.39557818187227706,"ci_low":0.3356929113906915,"estimate":0.36286478602980177,"me |
| CUSL | cusl_2 | {"bias":-0.0017624558068347618,"ci_high":0.46760398884050575,"ci_low":0.3854227929800265,"estimate":0.4326320044003447," |
| CUSL | cusl_3 | {"bias":-0.005238037992664868,"ci_high":0.3831533100516311,"ci_low":0.3235497678618354,"estimate":0.35706323897529035,"m |

## Cbsem: Summary

| Field | Value |
| --- | --- |
| ave | 0.5422, 0.6211, 1, 0.6392 |
| cfi | 0.9579 |
| chi_square | 102.3243 |
| composite_reliability | 0.7802, 0.8308, 1, 0.8405 |
| construct_names | COMP, LIKE, CUSA, CUSL |
| converged | false |
| df | 30 |
| f_ml | 0.2983 |
| gfi | 0.901 |
| indicator_names | comp_1, comp_2, comp_3, like_1, like_2, like_3, cusa, cusl_1, cusl_2, cusl_3 |
| iterations | 400 |
| n | 344 |
| p_value | 0 |
| parameters | 25 |
| r2 | 0, 0, 0.3382, 0.6819 |
| rmsea | 0.0838 |
| srmr | 0.0596 |
| tli | 0.9368 |

## Cbsem: Error Variances

| # | C1 | C2 | C3 |
| --- | --- | --- | --- |
| 1 | 0.493 | 0.469 | 0.411 |
| 2 | 0.327 | 0.384 | 0.426 |
| 3 | 0.000 |  |  |
| 4 | 0.460 | 0.195 | 0.428 |

## Cbsem: Implied Covariance

| # | C1 | C2 | C3 | C4 | C5 | C6 | C7 | C8 | C9 | C10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 1.000 | 0.519 | 0.546 | 0.449 | 0.430 | 0.415 | 0.322 | 0.257 | 0.314 | 0.264 |
| 2 | 0.519 | 1.000 | 0.559 | 0.459 | 0.440 | 0.424 | 0.329 | 0.263 | 0.321 | 0.270 |
| 3 | 0.546 | 0.559 | 1.000 | 0.484 | 0.463 | 0.447 | 0.347 | 0.277 | 0.338 | 0.285 |
| 4 | 0.449 | 0.459 | 0.484 | 1.000 | 0.644 | 0.621 | 0.477 | 0.432 | 0.528 | 0.445 |
| 5 | 0.430 | 0.440 | 0.463 | 0.644 | 1.000 | 0.595 | 0.457 | 0.414 | 0.505 | 0.426 |
| 6 | 0.415 | 0.424 | 0.447 | 0.621 | 0.595 | 1.000 | 0.441 | 0.399 | 0.488 | 0.411 |
| 7 | 0.322 | 0.329 | 0.347 | 0.477 | 0.457 | 0.441 | 1.000 | 0.544 | 0.665 | 0.560 |
| 8 | 0.257 | 0.263 | 0.277 | 0.432 | 0.414 | 0.399 | 0.544 | 1.000 | 0.660 | 0.556 |
| 9 | 0.314 | 0.321 | 0.338 | 0.528 | 0.505 | 0.488 | 0.665 | 0.660 | 1.000 | 0.679 |
| 10 | 0.264 | 0.270 | 0.285 | 0.445 | 0.426 | 0.411 | 0.560 | 0.556 | 0.679 | 1.000 |

## Cbsem: Latent Correlations

| # | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- |
| 1 | 1.000 | 0.769 | 0.452 | 0.491 |
| 2 | 0.769 | 1.000 | 0.582 | 0.717 |
| 3 | 0.452 | 0.582 | 1.000 | 0.740 |
| 4 | 0.491 | 0.717 | 0.740 | 1.000 |

## Cbsem: Latent Covariances

| # | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- |
| 1 | 0.507 | 0.449 | 0.322 | 0.257 |
| 2 | 0.449 | 0.673 | 0.477 | 0.432 |
| 3 | 0.322 | 0.477 | 1.000 | 0.544 |
| 4 | 0.257 | 0.432 | 0.544 | 0.540 |

## Cbsem: Loadings

| # | C1 | C2 | C3 |
| --- | --- | --- | --- |
| 1 | 1.000 | 1.023 | 1.077 |
| 2 | 1.000 | 0.957 | 0.924 |
| 3 | 1.000 |  |  |
| 4 | 1.000 | 1.221 | 1.029 |

## Cbsem: Observed Covariance

| # | C1 | C2 | C3 | C4 | C5 | C6 | C7 | C8 | C9 | C10 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 1.000 | 0.459 | 0.503 | 0.584 | 0.505 | 0.477 | 0.464 | 0.437 | 0.418 | 0.350 |
| 2 | 0.459 | 1.000 | 0.645 | 0.434 | 0.347 | 0.409 | 0.286 | 0.304 | 0.258 | 0.228 |
| 3 | 0.503 | 0.645 | 1.000 | 0.430 | 0.407 | 0.455 | 0.272 | 0.281 | 0.256 | 0.232 |
| 4 | 0.584 | 0.434 | 0.430 | 1.000 | 0.648 | 0.600 | 0.510 | 0.541 | 0.497 | 0.419 |
| 5 | 0.505 | 0.347 | 0.407 | 0.648 | 1.000 | 0.615 | 0.434 | 0.471 | 0.511 | 0.389 |
| 6 | 0.477 | 0.409 | 0.455 | 0.600 | 0.615 | 1.000 | 0.420 | 0.425 | 0.479 | 0.386 |
| 7 | 0.464 | 0.286 | 0.272 | 0.510 | 0.434 | 0.420 | 1.000 | 0.536 | 0.655 | 0.593 |
| 8 | 0.437 | 0.304 | 0.281 | 0.541 | 0.471 | 0.425 | 0.536 | 1.000 | 0.664 | 0.508 |
| 9 | 0.418 | 0.258 | 0.256 | 0.497 | 0.511 | 0.479 | 0.655 | 0.664 | 1.000 | 0.692 |
| 10 | 0.350 | 0.228 | 0.232 | 0.419 | 0.389 | 0.386 | 0.593 | 0.508 | 0.692 | 1.000 |

## Cbsem: Path Matrix

| # | C1 | C2 | C3 | C4 |
| --- | --- | --- | --- | --- |
| 1 | 0.000 | 0.000 | 0.016 | -0.158 |
| 2 | 0.000 | 0.000 | 0.698 | 0.493 |
| 3 | 0.000 | 0.000 | 0.000 | 0.360 |
| 4 | 0.000 | 0.000 | 0.000 | 0.000 |

## Cbsem: Standardized Loadings

| # | C1 | C2 | C3 |
| --- | --- | --- | --- |
| 1 | 0.712 | 0.728 | 0.767 |
| 2 | 0.820 | 0.785 | 0.758 |
| 3 | 1.000 |  |  |
| 4 | 0.735 | 0.897 | 0.756 |

## Cbsem Invariance: Summary

| Field | Value |
| --- | --- |
| group_a | 1 |
| group_b | 2 |
| group_column | servicetype |
| n_a | 125 |
| n_b | 219 |
| strict | false |

## Cbsem Invariance: Steps

| cfi | chi_square | constraints | delta_chi_square | delta_df | df | model | p_value | rmsea | srmr | supported | tli |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0.951 | 146.494 | No cross-group constraints |  |  | 60 | Configural |  | 0.065 | 0.070 |  | 0.926 |
| 0.951 | 151.150 | Equal loadings | -4.656 | 6 | 66 | Metric | 1.000 | 0.061 | 0.074 | true | 0.934 |
| 0.926 | 201.222 | Equal loadings and intercepts | -50.072 | 6 | 72 | Scalar | 1.000 | 0.072 | 0.074 | true | 0.908 |

## Cbsem Compare: Summary

| Field | Value |
| --- | --- |
| aic_a | 152.3243 |
| aic_b | 206.7156 |
| bic_a | 248.3403 |
| bic_b | 295.0504 |
| cfi_a | 0.9579 |
| cfi_b | 0.9251 |
| chi_square_a | 102.3243 |
| chi_square_b | 160.7156 |
| delta_chi_square | -58.3914 |
| delta_df | -2 |
| df_a | 30 |
| df_b | 32 |
| lower_aic | A |
| lower_bic | A |
| p_a | 0 |
| p_b | 0 |
| p_value | 0 |
| rmsea_a | 0.0838 |
| rmsea_b | 0.1083 |
| srmr_a | 0.0596 |
| srmr_b | 0.1094 |

