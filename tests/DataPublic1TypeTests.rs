// Native source-derived codec and presence assertions.
use openai::DataPublic1Types::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
fn Subset(actual: &Value, expected: &Value) -> bool {
    match expected {
        Value::Object(m) => actual.as_object().is_some_and(|a| {
            m.iter()
                .all(|(k, v)| a.get(k).is_some_and(|item| Subset(item, v)))
        }),
        Value::Array(v) => actual
            .as_array()
            .is_some_and(|a| a.len() == v.len() && a.iter().zip(v).all(|(a, e)| Subset(a, e))),
        _ => actual == expected,
    }
}
fn Check<T: DeserializeOwned + Serialize>(
    sample: &str,
    required: &[&str],
    nullable: &[&str],
    optionalNonNull: &[&str],
    requiredNonNull: &[&str],
) {
    let expected: Value = serde_json::from_str(sample).unwrap();
    let parsed: T = serde_json::from_value(expected.clone())
        .unwrap_or_else(|error| panic!("Model fixture rejected: {error}"));
    let wire = serde_json::to_value(parsed).unwrap();
    assert!(Subset(&wire, &expected));
    for key in required {
        let mut v = expected.clone();
        v.as_object_mut().unwrap().remove(*key);
        assert!(
            serde_json::from_value::<T>(v).is_err(),
            "Missing required: {key}"
        );
    }
    for key in nullable {
        let mut v = expected.clone();
        v[*key] = Value::Null;
        assert!(
            serde_json::from_value::<T>(v).is_ok(),
            "Required nullable: {key}"
        );
    }
    for key in optionalNonNull.iter().chain(requiredNonNull) {
        let mut v = expected.clone();
        v[*key] = Value::Null;
        assert!(
            serde_json::from_value::<T>(v).is_err(),
            "Explicit null not allowed: {key}"
        );
    }
}
#[test]
fn PublicDataPublic1Shape528A5E77CB699D6B() {
    Check::<GenAdminOrganizationAwsExternalStorageProvider>(
        r#"{"account_id":"fixture","bucket":"fixture","external_id":"fixture","region":"fixture","role_arn":"fixture","type":"aws"}"#,
        &[
            "account_id",
            "bucket",
            "external_id",
            "region",
            "role_arn",
            "type",
        ],
        &[],
        &[],
        &[
            "account_id",
            "bucket",
            "external_id",
            "region",
            "role_arn",
            "type",
        ],
    );
}
#[test]
fn PublicDataPublic1Shape49523AD6DAB1D7E0() {
    Check::<GenAdminOrganizationAzureExternalStorageProvider>(
        r#"{"account_name":"fixture","container":"fixture","region":"fixture","resource_group":"fixture","subscription_id":"fixture","tenant_id":"fixture","type":"azure"}"#,
        &[
            "account_name",
            "container",
            "region",
            "resource_group",
            "subscription_id",
            "tenant_id",
            "type",
        ],
        &[],
        &[],
        &[
            "account_name",
            "container",
            "region",
            "resource_group",
            "subscription_id",
            "tenant_id",
            "type",
        ],
    );
}
#[test]
fn PublicDataPublic1Shape694B1CA26A73A08F() {
    Check::<PublicAdminOrganizationCostQuantityUnit>(r#""fixture""#, &[], &[], &[], &[]);
}
#[test]
fn PublicDataPublic1ShapeD4483A6F0CEB8F80() {
    Check::<GenAdminOrganizationCustomEndpointProvider>(
        r#"{"endpoint_url":"fixture","signing_secret_hint":"fixture","type":"custom_endpoint","signing_secret":"fixture"}"#,
        &["endpoint_url", "signing_secret_hint", "type"],
        &[],
        &[],
        &["endpoint_url", "signing_secret_hint", "type"],
    );
}
#[test]
fn PublicDataPublic1ShapeEE8B9060A4F158E7() {
    Check::<GenAdminOrganizationGcpExternalStorageProvider>(
        r#"{"audience":"fixture","bucket":"fixture","region":"fixture","type":"gcp","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}"#,
        &[
            "audience",
            "bucket",
            "region",
            "type",
            "workload_identity_pool_id",
            "workload_identity_project_number",
            "workload_identity_provider_id",
        ],
        &[],
        &[],
        &[
            "audience",
            "bucket",
            "region",
            "type",
            "workload_identity_pool_id",
            "workload_identity_project_number",
            "workload_identity_provider_id",
        ],
    );
}
#[test]
fn PublicDataPublic1Shape65133DDD8096212A() {
    Check::<GenAdminOrganizationOciExternalStorageProvider>(
        r#"{"bucket":"fixture","region":"fixture","tenancy_ocid":"fixture","type":"oci"}"#,
        &["bucket", "region", "tenancy_ocid", "type"],
        &[],
        &[],
        &["bucket", "region", "tenancy_ocid", "type"],
    );
}
#[test]
fn PublicDataPublic1ShapeC533B2CCDB02CF09() {
    Check::<PublicAdminOrganizationProjectResidency>(r#""GLOBAL""#, &[], &[], &[], &[]);
    Check::<PublicAdminOrganizationProjectResidency>(
        r#""US_STORAGE_PROCESSING""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicAdminOrganizationProjectResidency>(
        r#""EU_STORAGE_PROCESSING""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicAdminOrganizationProjectResidency>(r#""JP_STORAGE""#, &[], &[], &[], &[]);
    Check::<PublicAdminOrganizationProjectResidency>(
        r#""JP_STORAGE_PROCESSING""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicAdminOrganizationProjectResidency>(r#""KR_STORAGE""#, &[], &[], &[], &[]);
    Check::<PublicAdminOrganizationProjectResidency>(r#""CA_STORAGE""#, &[], &[], &[], &[]);
    Check::<PublicAdminOrganizationProjectResidency>(r#""SG_STORAGE""#, &[], &[], &[], &[]);
    Check::<PublicAdminOrganizationProjectResidency>(r#""IN_STORAGE""#, &[], &[], &[], &[]);
    Check::<PublicAdminOrganizationProjectResidency>(
        r#""IN_STORAGE_PROCESSING""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicAdminOrganizationProjectResidency>(r#""AU_STORAGE""#, &[], &[], &[], &[]);
    Check::<PublicAdminOrganizationProjectResidency>(
        r#""AU_STORAGE_PROCESSING""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicAdminOrganizationProjectResidency>(r#""GB_STORAGE""#, &[], &[], &[], &[]);
    Check::<PublicAdminOrganizationProjectResidency>(r#""AE_STORAGE""#, &[], &[], &[], &[]);
    Check::<PublicAdminOrganizationProjectResidency>(
        r#""AE_STORAGE_PROCESSING""#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicDataPublic1ShapeCBD28F3CD7186836() {
    Check::<PublicAdminOrganizationProjectsProjectOptionalServiceTier>(
        r#""flex""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicAdminOrganizationProjectsProjectOptionalServiceTier>(
        r#""fast""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicAdminOrganizationProjectsProjectOptionalServiceTier>(
        r#""ultrafast""#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicDataPublic1Shape63ED6131F6F9225E() {
    Check::<GenEvalsCreateEvalCompletionsRunDataSource>(
        r#"{"source":{"content":[{"fixture":true}],"type":"file_content"},"type":"completions","input_messages":{"template":[{"fixture":true}],"type":"template"},"model":"fixture","sampling_params":{"max_completion_tokens":1,"reasoning_effort":"none","response_format":{"fixture":true},"seed":1,"temperature":0.5,"tools":[{"function":{"fixture":true},"type":"function"}],"top_p":0.5}}"#,
        &["source", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicDataPublic1ShapeA4543FA4220D8DC1() {
    Check::<GenEvalsCreateEvalJSONLRunDataSource>(
        r#"{"source":{"content":[{"fixture":true}],"type":"file_content"},"type":"jsonl"}"#,
        &["source", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicDataPublic1Shape6671A6FF3878E99C() {
    Check::<GenFineTuningDpoHyperparameters>(
        r#"{"batch_size":"auto","beta":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicDataPublic1ShapeFD9800DEEB98C660() {
    Check::<GenFineTuningDpoMethod>(
        r#"{"hyperparameters":{"batch_size":"auto","beta":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicDataPublic1Shape1F4142F73643CDA2() {
    Check::<GenFineTuningFineTuningJob>(
        r#"{"id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":"auto","beta":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}}}"#,
        &[
            "id",
            "created_at",
            "hyperparameters",
            "model",
            "object",
            "organization_id",
            "result_files",
            "seed",
            "status",
            "training_file",
        ],
        &[],
        &[],
        &[
            "id",
            "created_at",
            "model",
            "object",
            "organization_id",
            "result_files",
            "seed",
            "status",
            "training_file",
        ],
    );
}
#[test]
fn PublicDataPublic1Shape316F9266DBC87EB2() {
    Check::<GenFineTuningFineTuningJobEvent>(
        r#"{"id":"fixture","created_at":1,"level":"info","message":"fixture","object":"fine_tuning.job.event","data":{"fixture":true},"type":"message"}"#,
        &["id", "created_at", "level", "message", "object"],
        &[],
        &[],
        &["id", "created_at", "level", "message", "object"],
    );
}
#[test]
fn PublicDataPublic1Shape49B324B633EEB025() {
    Check::<PublicFineTuningFineTuningJobIntegration>(
        r#"{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicDataPublic1Shape9677057A21B99163() {
    Check::<GenFineTuningFineTuningJobWandbIntegration>(
        r#"{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}"#,
        &["project"],
        &[],
        &[],
        &["project"],
    );
}
#[test]
fn PublicDataPublic1Shape7B3D6EDE5B90CEF0() {
    Check::<GenFineTuningFineTuningJobWandbIntegrationObject>(
        r#"{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}"#,
        &["type", "wandb"],
        &[],
        &[],
        &["type", "wandb"],
    );
}
#[test]
fn PublicDataPublic1Shape6512345D005596BD() {
    Check::<GenFineTuningReinforcementHyperparameters>(
        r#"{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicDataPublic1ShapeED7539E241D084D9() {
    Check::<GenFineTuningReinforcementMethod>(
        r#"{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}}"#,
        &["grader"],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicDataPublic1Shape90C6702DB5D45856() {
    Check::<GenFineTuningSupervisedHyperparameters>(
        r#"{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicDataPublic1ShapeAE3BC8FF4A634D4C() {
    Check::<GenFineTuningSupervisedMethod>(
        r#"{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicDataPublic1Shape589976AF613FC446() {
    Check::<GenFineTuningAlphaGraderRunResponse>(
        r#"{"metadata":{"errors":{"formula_parse_error":true,"invalid_variable_error":true,"model_grader_parse_error":true,"model_grader_refusal_error":true,"model_grader_server_error":true,"model_grader_server_error_details":"fixture","other_error":true,"python_grader_runtime_error":true,"python_grader_runtime_error_details":"fixture","python_grader_server_error":true,"python_grader_server_error_type":"fixture","sample_parse_error":true,"truncated_observation_error":true,"unresponsive_reward_error":true},"execution_time":0.5,"name":"fixture","sampled_model_name":"fixture","scores":{"fixture":{"fixture":true}},"token_usage":1,"type":"fixture"},"model_grader_token_usage_per_model":{"fixture":{"fixture":true}},"reward":0.5,"sub_rewards":{"fixture":{"fixture":true}}}"#,
        &[
            "metadata",
            "model_grader_token_usage_per_model",
            "reward",
            "sub_rewards",
        ],
        &[],
        &[],
        &["reward"],
    );
}
#[test]
fn PublicDataPublic1ShapeB37E0D1F8F0FF80A() {
    Check::<GenFineTuningAlphaGraderValidateResponse>(
        r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicDataPublic1ShapeFDA7A0179F340805() {
    Check::<GenFineTuningCheckpointsPermissionCreateResponse>(
        r#"{"id":"fixture","created_at":1,"object":"checkpoint.permission","project_id":"fixture"}"#,
        &["id", "created_at", "object", "project_id"],
        &[],
        &[],
        &["id", "created_at", "object", "project_id"],
    );
}
#[test]
fn PublicDataPublic1Shape024ABD03FAB9E4E2() {
    Check::<GenFineTuningCheckpointsPermissionDeleteResponse>(
        r#"{"id":"fixture","deleted":true,"object":"checkpoint.permission"}"#,
        &["id", "deleted", "object"],
        &[],
        &[],
        &["id", "deleted", "object"],
    );
}
#[test]
fn PublicDataPublic1Shape8A669FFB9FF1D7CE() {
    Check::<GenFineTuningCheckpointsPermissionListResponse>(
        r#"{"id":"fixture","created_at":1,"object":"checkpoint.permission","project_id":"fixture"}"#,
        &["id", "created_at", "object", "project_id"],
        &[],
        &[],
        &["id", "created_at", "object", "project_id"],
    );
}
#[test]
fn PublicDataPublic1Shape13CF8310AF9BE072() {
    Check::<GenFineTuningCheckpointsPermissionRetrieveResponse>(
        r#"{"data":[{"id":"fixture","created_at":1,"object":"checkpoint.permission","project_id":"fixture"}],"has_more":true,"object":"list","first_id":"fixture","last_id":"fixture"}"#,
        &["data", "has_more", "object"],
        &[],
        &[],
        &["data", "has_more", "object"],
    );
}
#[test]
fn PublicDataPublic1Shape5DE54D97E756D3FB() {
    Check::<GenFineTuningJobsFineTuningJobCheckpoint>(
        r#"{"id":"fixture","created_at":1,"fine_tuned_model_checkpoint":"fixture","fine_tuning_job_id":"fixture","metrics":{"full_valid_loss":0.5,"full_valid_mean_token_accuracy":0.5,"step":0.5,"train_loss":0.5,"train_mean_token_accuracy":0.5,"valid_loss":0.5,"valid_mean_token_accuracy":0.5},"object":"fine_tuning.job.checkpoint","step_number":1}"#,
        &[
            "id",
            "created_at",
            "fine_tuned_model_checkpoint",
            "fine_tuning_job_id",
            "metrics",
            "object",
            "step_number",
        ],
        &[],
        &[],
        &[
            "id",
            "created_at",
            "fine_tuned_model_checkpoint",
            "fine_tuning_job_id",
            "metrics",
            "object",
            "step_number",
        ],
    );
}
#[test]
fn PublicDataPublic1ShapeE7A1AEEC62C12FBF() {
    Check::<PublicGradersGraderInputs>(r#"[{"fixture":true}]"#, &[], &[], &[], &[]);
}
#[test]
fn PublicDataPublic1Shape92B16428D43AB1EA() {
    Check::<GenGradersLabelModelGrader>(
        r#"{"input":[{"content":{"fixture":true},"role":"user","type":"message"}],"labels":["fixture"],"model":"fixture","name":"fixture","passing_labels":["fixture"],"type":"label_model"}"#,
        &["input", "labels", "model", "name", "passing_labels", "type"],
        &[],
        &[],
        &["labels", "model", "name", "passing_labels", "type"],
    );
}
#[test]
fn PublicDataPublic1ShapeA0B32A384D230D06() {
    Check::<GenGradersMultiGrader>(
        r#"{"calculate_output":"fixture","graders":{"fixture":true},"name":"fixture","type":"multi"}"#,
        &["calculate_output", "graders", "name", "type"],
        &[],
        &[],
        &["calculate_output", "name", "type"],
    );
}
#[test]
fn PublicDataPublic1Shape8A74D7D062CF6C2D() {
    Check::<GenGradersPythonGrader>(
        r#"{"name":"fixture","source":"fixture","type":"python","image_tag":"fixture"}"#,
        &["name", "source", "type"],
        &[],
        &[],
        &["name", "source", "type"],
    );
}
#[test]
fn PublicDataPublic1Shape9DA52A35A9B1B3C0() {
    Check::<GenGradersScoreModelGrader>(
        r#"{"input":[{"fixture":true}],"model":"fixture","name":"fixture","type":"score_model","range":[0.5],"sampling_params":{"fixture":true}}"#,
        &["input", "model", "name", "type"],
        &[],
        &[],
        &["model", "name", "type"],
    );
}
#[test]
fn PublicDataPublic1ShapeE0793836B7DCB487() {
    Check::<GenGradersStringCheckGrader>(
        r#"{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"}"#,
        &["input", "name", "operation", "reference", "type"],
        &[],
        &[],
        &["input", "name", "operation", "reference", "type"],
    );
}
#[test]
fn PublicDataPublic1Shape1B7A836D14B62981() {
    Check::<GenGradersTextSimilarityGrader>(
        r#"{"evaluation_metric":"cosine","input":"fixture","name":"fixture","reference":"fixture","type":"text_similarity"}"#,
        &["evaluation_metric", "input", "name", "reference", "type"],
        &[],
        &[],
        &["evaluation_metric", "input", "name", "reference", "type"],
    );
}
#[test]
fn PublicDataPublic1Shape16D44A3463700BA6() {
    Check::<GenVectorStoresFileContentResponse>(
        r#"{"text":"fixture","type":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicDataPublic1Shape60E801024FF992D6() {
    Check::<GenVectorStoresVectorStoreFile>(
        r#"{"id":"fixture","created_at":1,"last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"}}"#,
        &[
            "id",
            "created_at",
            "object",
            "status",
            "usage_bytes",
            "vector_store_id",
        ],
        &[],
        &[],
        &[
            "id",
            "created_at",
            "object",
            "status",
            "usage_bytes",
            "vector_store_id",
        ],
    );
}
#[test]
fn PublicDataPublic1ShapeE6D552417390A84C() {
    Check::<GenVectorStoresVectorStoreFileBatch>(
        r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#,
        &[
            "id",
            "created_at",
            "file_counts",
            "object",
            "status",
            "vector_store_id",
        ],
        &[],
        &[],
        &[
            "id",
            "created_at",
            "file_counts",
            "object",
            "status",
            "vector_store_id",
        ],
    );
}
#[test]
fn PublicDataPublic1Shape217FC9E4EBED7F2E() {
    Check::<GenVectorStoresVectorStoreFileDeleted>(
        r#"{"id":"fixture","deleted":true,"object":"vector_store.file.deleted"}"#,
        &["id", "deleted", "object"],
        &[],
        &[],
        &["id", "deleted", "object"],
    );
}
#[test]
fn PublicDataPublic1ShapeD92AE0E378A18906() {
    Check::<GenWebhooksWebhookEndpointList>(
        r#"{"data":[{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","url":"fixture","updated_at":1}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#,
        &["data", "has_more", "object"],
        &[],
        &[],
        &["data", "has_more", "object"],
    );
}
