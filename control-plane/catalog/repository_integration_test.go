package catalog

import (
	"context"
	"os"
	"testing"

	"github.com/jackc/pgx/v5/pgxpool"
)

func TestCatalogIntegration(t *testing.T) {
	dsn := os.Getenv("OPENDPP_TEST_SOCKET")
	if dsn == "" {
		t.Skip("no disposable PostgreSQL socket available")
	}

	pool, err := pgxpool.New(context.Background(), dsn)
	if err != nil {
		t.Fatalf("cannot create pool: %v", err)
	}
	defer pool.Close()

	q := NewQueries(pool)
	ctx := context.Background()

	// Test repository CRUD
	t.Run("repository", func(t *testing.T) {
		id, err := q.CreateRepository(ctx, Repository{
			Name:        "test-repo",
			Type:        "LOCAL",
			Path:        "/var/lib/opendpp/repo",
			Encryption:  true,
			Status:      "online",
		})
		if err != nil {
			t.Fatalf("CreateRepository: %v", err)
		}

		got, err := q.GetRepository(ctx, id)
		if err != nil {
			t.Fatalf("GetRepository: %v", err)
		}
		if got.Name != "test-repo" {
			t.Errorf("GetRepository.Name = %q", got.Name)
		}

		repos, err := q.ListRepositories(ctx)
		if err != nil {
			t.Fatalf("ListRepositories: %v", err)
		}
		found := false
		for _, r := range repos {
			if r.ID == id {
				found = true
			}
		}
		if !found {
			t.Error("ListRepositories does not contain created repo")
		}

		if err := q.DeleteRepository(ctx, id); err != nil {
			t.Fatalf("DeleteRepository: %v", err)
		}
	})

	// Test policy CRUD
	t.Run("policy", func(t *testing.T) {
		id, err := q.CreatePolicy(ctx, Policy{
			Name:         "test-policy",
			TargetType:   "instance",
			Target:       "vm-01",
			Project:      "default",
			IntervalMin:  60,
			RetentionCnt: 7,
			Enabled:      true,
		})
		if err != nil {
			t.Fatalf("CreatePolicy: %v", err)
		}

		got, err := q.GetPolicy(ctx, id)
		if err != nil {
			t.Fatalf("GetPolicy: %v", err)
		}
		if got.Name != "test-policy" {
			t.Errorf("GetPolicy.Name = %q", got.Name)
		}

		if err := q.DeletePolicy(ctx, id); err != nil {
			t.Fatalf("DeletePolicy: %v", err)
		}
	})

	// Test recovery point CRUD
	t.Run("recovery_point", func(t *testing.T) {
		// First create a repo and policy
		repoID, _ := q.CreateRepository(ctx, Repository{
			Name: "test-repo-rp", Type: "LOCAL", Path: "/tmp/rp",
		})
		policyID, _ := q.CreatePolicy(ctx, Policy{
			Name: "test-policy-rp", TargetType: "instance",
			Project: "default", IntervalMin: 60, RetentionCnt: 7,
		})

		rpID, err := q.CreateRecoveryPoint(ctx, RecoveryPoint{
			PolicyID:      policyID,
			InstanceName:  "vm-01",
			Project:       "default",
			RepositoryID:  repoID,
			ArchiveSize:   1024,
			Status:        "completed",
		})
		if err != nil {
			t.Fatalf("CreateRecoveryPoint: %v", err)
		}

		points, err := q.ListRecoveryPoints(ctx, &policyID)
		if err != nil {
			t.Fatalf("ListRecoveryPoints: %v", err)
		}
		if len(points) != 1 {
			t.Errorf("ListRecoveryPoints = %d, want 1", len(points))
		}

		// Test overview
		overview, err := q.GetOverview(ctx)
		if err != nil {
			t.Fatalf("GetOverview: %v", err)
		}
		if overview.Policies < 1 {
			t.Errorf("GetOverview.Policies = %d, want >= 1", overview.Policies)
		}

		// Cleanup
		q.DeleteRecoveryPoint(ctx, rpID) // nolint: errcheck - cleanup only
		q.DeletePolicy(ctx, policyID)    // nolint: errcheck - cleanup only
		q.DeleteRepository(ctx, repoID)  // nolint: errcheck - cleanup only
	})

	// Test job and run
	t.Run("job_and_run", func(t *testing.T) {
		repoID, _ := q.CreateRepository(ctx, Repository{
			Name: "test-repo-job", Type: "LOCAL", Path: "/tmp/job",
		})
		policyID, _ := q.CreatePolicy(ctx, Policy{
			Name: "test-policy-job", TargetType: "instance",
			Project: "default", IntervalMin: 60, RetentionCnt: 7,
		})

		jobID, err := q.CreateJob(ctx, Job{
			Name:         "test-job",
			SourceType:   "instance",
			SourceID:     "vm-01",
			RepositoryID: repoID,
			PolicyID:     policyID,
			Priority:     5,
			Concurrency:  1,
		})
		if err != nil {
			t.Fatalf("CreateJob: %v", err)
		}

		runID, err := q.CreateRun(ctx, Run{
			JobID:         jobID,
			RepositoryID:  repoID,
			Status:        "success",
			BytesRead:     1024,
			BytesWritten:  512,
		})
		if err != nil {
			t.Fatalf("CreateRun: %v", err)
		}

		runs, err := q.ListRuns(ctx, &jobID)
		if err != nil {
			t.Fatalf("ListRuns: %v", err)
		}
		if len(runs) != 1 {
			t.Errorf("ListRuns = %d, want 1", len(runs))
		}

		// Cleanup
		q.DeleteRepository(ctx, repoID) // nolint: errcheck
		q.DeletePolicy(ctx, policyID)   // nolint: errcheck
		_ = runID                       // nolint: errcheck - cleanup handled by cascade
	})

	// Test restore job and audit
	t.Run("restore_and_audit", func(t *testing.T) {
		repoID, _ := q.CreateRepository(ctx, Repository{
			Name: "test-repo-restore", Type: "LOCAL", Path: "/tmp/restore",
		})
		policyID, _ := q.CreatePolicy(ctx, Policy{
			Name: "test-policy-restore", TargetType: "instance",
			Project: "default", IntervalMin: 60, RetentionCnt: 7,
		})
		rpID, _ := q.CreateRecoveryPoint(ctx, RecoveryPoint{
			PolicyID:      policyID,
			InstanceName:  "vm-01",
			Project:       "default",
			RepositoryID:  repoID,
			ArchiveSize:   2048,
			Status:        "completed",
		})

		rjID, err := q.CreateRestoreJob(ctx, RestoreJob{
			RecoveryPointID: rpID,
			TargetName:      "vm-01-restored",
			TargetProject:   "default",
			Overwrite:       false,
		})
		if err != nil {
			t.Fatalf("CreateRestoreJob: %v", err)
		}

		if err := q.CreateAudit(ctx, AuditEvent{
			Actor:     "admin",
			Action:    "restore",
			Resource:  "vm-01",
			Outcome:   "success",
		}); err != nil {
			t.Fatalf("CreateAudit: %v", err)
		}

		audits, err := q.ListAudit(ctx, 10)
		if err != nil {
			t.Fatalf("ListAudit: %v", err)
		}
		if len(audits) == 0 {
			t.Error("ListAudit returned empty")
		}

		// Cleanup
		q.DeleteRepository(ctx, repoID) // nolint: errcheck
		q.DeletePolicy(ctx, policyID)   // nolint: errcheck
		_ = rjID                        // nolint: errcheck - cleanup by cascade
	})
}