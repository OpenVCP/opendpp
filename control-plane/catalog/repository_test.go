package catalog

import (
	"context"
	"testing"
	"time"

	"github.com/google/uuid"
	"github.com/jackc/pgx/v5/pgxpool"
)

func TestRepositoryCRUD(t *testing.T) {
	pool, err := pgxpool.New(context.Background(), "host=/tmp/openvcp-pg.test dbname=postgres user=postgres sslmode=disable")
	if err != nil {
		t.Skip("no disposable PostgreSQL socket available: " + err.Error())
	}
	defer pool.Close()

	q := NewQueries(pool)
	ctx := context.Background()

	// Create
	repo := Repository{
		Name:        "test-repo",
		Description: "A test repository",
		Type:        "LOCAL",
		Path:        "/var/lib/opendpp/repo",
		Encryption:  true,
		Compression: true,
		Immutable:   false,
		Status:      "online",
	}
	id, err := q.CreateRepository(ctx, repo)
	if err != nil {
		t.Fatalf("CreateRepository: %v", err)
	}
	if id == uuid.Nil {
		t.Fatal("CreateRepository returned nil UUID")
	}

	// Get
	got, err := q.GetRepository(ctx, id)
	if err != nil {
		t.Fatalf("GetRepository: %v", err)
	}
	if got.Name != "test-repo" {
		t.Errorf("GetRepository.Name = %q, want %q", got.Name, "test-repo")
	}
	if got.Type != "LOCAL" {
		t.Errorf("GetRepository.Type = %q, want %q", got.Type, "LOCAL")
	}
	if !got.Encryption {
		t.Error("GetRepository.Encryption = false, want true")
	}

	// List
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
		t.Error("ListRepositories does not contain created repository")
	}

	// Update
	repo.Name = "test-repo-updated"
	if err := q.UpdateRepository(ctx, id, repo); err != nil {
		t.Fatalf("UpdateRepository: %v", err)
	}
	got, err = q.GetRepository(ctx, id)
	if err != nil {
		t.Fatalf("GetRepository after update: %v", err)
	}
	if got.Name != "test-repo-updated" {
		t.Errorf("UpdateRepository.Name = %q, want %q", got.Name, "test-repo-updated")
	}

	// Test
	if err := q.TestRepository(ctx, id); err != nil {
		t.Fatalf("TestRepository: %v", err)
	}

	// Delete
	if err := q.DeleteRepository(ctx, id); err != nil {
		t.Fatalf("DeleteRepository: %v", err)
	}
	if _, err := q.GetRepository(ctx, id); err != ErrNotFound {
		t.Errorf("GetRepository after delete: expected ErrNotFound, got %v", err)
	}
}

func TestPolicyCRUD(t *testing.T) {
	pool, err := pgxpool.New(context.Background(), "host=/tmp/openvcp-pg.test dbname=postgres user=postgres sslmode=disable")
	if err != nil {
		t.Skip("no disposable PostgreSQL socket available: " + err.Error())
	}
	defer pool.Close()

	q := NewQueries(pool)
	ctx := context.Background()

	// Create
	policy := Policy{
		Name:         "test-policy",
		Description:  "A test policy",
		TargetType:   "instance",
		Target:       "vm-01",
		Project:      "default",
		IntervalMin:  1440,
		RetentionCnt: 7,
		Enabled:      true,
		Status:       "idle",
	}
	id, err := q.CreatePolicy(ctx, policy)
	if err != nil {
		t.Fatalf("CreatePolicy: %v", err)
	}
	if id == uuid.Nil {
		t.Fatal("CreatePolicy returned nil UUID")
	}

	// Get
	got, err := q.GetPolicy(ctx, id)
	if err != nil {
		t.Fatalf("GetPolicy: %v", err)
	}
	if got.Name != "test-policy" {
		t.Errorf("GetPolicy.Name = %q, want %q", got.Name, "test-policy")
	}
	if got.RetentionCnt != 7 {
		t.Errorf("GetPolicy.RetentionCnt = %d, want %d", got.RetentionCnt, 7)
	}

	// List
	policies, err := q.ListPolicies(ctx)
	if err != nil {
		t.Fatalf("ListPolicies: %v", err)
	}
	found := false
	for _, p := range policies {
		if p.ID == id {
			found = true
		}
	}
	if !found {
		t.Error("ListPolicies does not contain created policy")
	}

	// Update
	policy.Name = "test-policy-updated"
	policy.RetentionCnt = 14
	if err := q.UpdatePolicy(ctx, id, policy); err != nil {
		t.Fatalf("UpdatePolicy: %v", err)
	}
	got, err = q.GetPolicy(ctx, id)
	if err != nil {
		t.Fatalf("GetPolicy after update: %v", err)
	}
	if got.Name != "test-policy-updated" {
		t.Errorf("UpdatePolicy.Name = %q, want %q", got.Name, "test-policy-updated")
	}
	if got.RetentionCnt != 14 {
		t.Errorf("UpdatePolicy.RetentionCnt = %d, want %d", got.RetentionCnt, 14)
	}

	// Delete
	if err := q.DeletePolicy(ctx, id); err != nil {
		t.Fatalf("DeletePolicy: %v", err)
	}
	if _, err := q.GetPolicy(ctx, id); err != ErrNotFound {
		t.Errorf("GetPolicy after delete: expected ErrNotFound, got %v", err)
	}
}

func TestOverview(t *testing.T) {
	pool, err := pgxpool.New(context.Background(), "host=/tmp/openvcp-pg.test dbname=postgres user=postgres sslmode=disable")
	if err != nil {
		t.Skip("no disposable PostgreSQL socket available: " + err.Error())
	}
	defer pool.Close()

	q := NewQueries(pool)
	ctx := context.Background()

	overview, err := q.GetOverview(ctx)
	if err != nil {
		t.Fatalf("GetOverview: %v", err)
	}
	if overview.Policies < 0 {
		t.Errorf("GetOverview.Policies = %d, want >= 0", overview.Policies)
	}
	if overview.PoliciesActive < 0 {
		t.Errorf("GetOverview.PoliciesActive = %d, want >= 0", overview.PoliciesActive)
	}
	if overview.RecoveryPoints < 0 {
		t.Errorf("GetOverview.RecoveryPoints = %d, want >= 0", overview.RecoveryPoints)
	}
	if overview.TotalBytes < 0 {
		t.Errorf("GetOverview.TotalBytes = %d, want >= 0", overview.TotalBytes)
	}

	_ = time.Now()
}