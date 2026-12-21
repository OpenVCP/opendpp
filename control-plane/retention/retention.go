// Package retention implementa o engine de retenção de backups.
// Suporta retenção simples (número de cópias) e GFS (Grandfather-Father-Son).
package retention

import (
	"context"
	"errors"
	"fmt"
	"time"

	"github.com/OpenVCP/opendpp/control-plane/catalog"
)

// ErrRetentionNotFound é retornado quando uma política de retenção não é encontrada.
var ErrRetentionNotFound = errors.New("retention policy not found")

// RetentionPolicy define uma política de retenção.
type RetentionPolicy struct {
	ID             string    `json:"id"`
	PolicyID       string    `json:"policy_id"`
	Name           string    `json:"name"`
	RetentionCount int       `json:"retention_count"` // Número de cópias a manter
	Daily          int       `json:"daily"`           // Cópias diárias (GFS)
	Weekly         int       `json:"weekly"`          // Cópias semanais (GFS)
	Monthly        int       `json:"monthly"`         // Cópias mensais (GFS)
	Yearly         int       `json:"yearly"`          // Cópias anuais (GFS)
	Enabled        bool      `json:"enabled"`
	CreatedAt      time.Time `json:"created_at"`
	UpdatedAt      time.Time `json:"updated_at"`
}

// RetentionResult contém o resultado de uma execução de retenção.
type RetentionResult struct {
	PolicyID   string   `json:"policy_id"`
	Keep       []string `json:"keep"`       // IDs dos recovery points a manter
	Delete     []string `json:"delete"`     // IDs dos recovery points a excluir
	DryRun     bool     `json:"dry_run"`    // Se foi apenas simulação
	Total      int      `json:"total"`      // Total de recovery points
	Kept       int      `json:"kept"`       // Quantidade mantida
	Deleted    int      `json:"deleted"`    // Quantidade excluída
}

// RetentionEngine gerencia a retenção de backups.
type RetentionEngine struct {
	store *catalog.Queries
}

// NewRetentionEngine cria um novo RetentionEngine.
func NewRetentionEngine(store *catalog.Queries) *RetentionEngine {
	return &RetentionEngine{store: store}
}

// Evaluate avalia uma política de retenção contra uma lista de recovery points.
func (r *RetentionEngine) Evaluate(policy RetentionPolicy, points []catalog.RecoveryPoint) (*RetentionResult, error) {
	if len(points) == 0 {
		return &RetentionResult{
			PolicyID:  policy.PolicyID,
			Keep:      []string{},
			Delete:    []string{},
			DryRun:    true,
			Total:     0,
			Kept:      0,
			Deleted:   0,
		}, nil
	}

	// Ordenar por data de criação (mais recente primeiro)
	sorted := make([]catalog.RecoveryPoint, len(points))
	copy(sorted, points)
	for i := 0; i < len(sorted); i++ {
		for j := i + 1; j < len(sorted); j++ {
			if sorted[j].CreatedAt.After(sorted[i].CreatedAt) {
				sorted[i], sorted[j] = sorted[j], sorted[i]
			}
		}
	}

	retentionCount := policy.RetentionCount
	if retentionCount <= 0 {
		retentionCount = 7 // default
	}

	var keep []catalog.RecoveryPoint
	var delete []catalog.RecoveryPoint

	if len(sorted) <= retentionCount {
		keep = sorted
		delete = []catalog.RecoveryPoint{}
	} else {
		keep = sorted[:retentionCount]
		delete = sorted[retentionCount:]
	}

	keepIDs := make([]string, 0, len(keep))
	for _, k := range keep {
		keepIDs = append(keepIDs, k.ID.String())
	}

	deleteIDs := make([]string, 0, len(delete))
	for _, d := range delete {
		deleteIDs = append(deleteIDs, d.ID.String())
	}

	return &RetentionResult{
		PolicyID:  policy.PolicyID,
		Keep:      keepIDs,
		Delete:    deleteIDs,
		DryRun:    true,
		Total:     len(sorted),
		Kept:      len(keep),
		Deleted:   len(delete),
	}, nil
}

// EvaluateGFS avalia retenção GFS (Grandfather-Father-Son).
func (r *RetentionEngine) EvaluateGFS(policy RetentionPolicy, points []catalog.RecoveryPoint) (*RetentionResult, error) {
	if len(points) == 0 {
		return &RetentionResult{
			PolicyID: policy.PolicyID,
			Keep:     []string{},
			Delete:   []string{},
			DryRun:   true,
			Total:    0,
			Kept:     0,
			Deleted:  0,
		}, nil
	}

	// Ordenar por data de criação (mais recente primeiro)
	sorted := make([]catalog.RecoveryPoint, len(points))
	copy(sorted, points)
	for i := 0; i < len(sorted); i++ {
		for j := i + 1; j < len(sorted); j++ {
			if sorted[j].CreatedAt.After(sorted[i].CreatedAt) {
				sorted[i], sorted[j] = sorted[j], sorted[i]
			}
		}
	}

	now := time.Now()

	keep := make(map[string]bool)

	// Daily: manter um backup por dia nos últimos N dias
	dailyCount := policy.Daily
	if dailyCount <= 0 {
		dailyCount = 7
	}
	dailyCutoff := now.AddDate(0, 0, -dailyCount)
	dailyKept := make(map[time.Time]bool)
	for _, p := range sorted {
		day := time.Date(p.CreatedAt.Year(), p.CreatedAt.Month(), p.CreatedAt.Day(), 0, 0, 0, 0, p.CreatedAt.Location())
		if day.After(dailyCutoff) && !dailyKept[day] {
			keep[p.ID.String()] = true
			dailyKept[day] = true
		}
	}

	// Weekly: manter um backup por semana nas últimas N semanas
	weeklyCount := policy.Weekly
	if weeklyCount <= 0 {
		weeklyCount = 4
	}
	weeklyCutoff := now.AddDate(0, 0, -weeklyCount*7)
	weeklyKept := make(map[int]bool) // ano-semana
	for _, p := range sorted {
		if keep[p.ID.String()] {
			continue
		}
		year, week := p.CreatedAt.ISOWeek()
		if weeklyKept[year*100+week] {
			continue
		}
		if p.CreatedAt.After(weeklyCutoff) {
			keep[p.ID.String()] = true
			weeklyKept[year*100+week] = true
		}
	}

	// Monthly: manter um backup por mês nos últimos N meses
	monthlyCount := policy.Monthly
	if monthlyCount <= 0 {
		monthlyCount = 3
	}
	monthlyCutoff := now.AddDate(0, -monthlyCount, 0)
	monthlyKept := make(map[string]bool) // "2024-01"
	for _, p := range sorted {
		if keep[p.ID.String()] {
			continue
		}
		monthKey := fmt.Sprintf("%04d-%02d", p.CreatedAt.Year(), p.CreatedAt.Month())
		if monthlyKept[monthKey] {
			continue
		}
		if p.CreatedAt.After(monthlyCutoff) {
			keep[p.ID.String()] = true
			monthlyKept[monthKey] = true
		}
	}

	// Yearly: manter um backup por ano nos últimos N anos
	yearlyCount := policy.Yearly
	if yearlyCount <= 0 {
		yearlyCount = 1
	}
	yearlyCutoff := now.AddDate(-yearlyCount, 0, 0)
	yearlyKept := make(map[int]bool)
	for _, p := range sorted {
		if keep[p.ID.String()] {
			continue
		}
		if yearlyKept[p.CreatedAt.Year()] {
			continue
		}
		if p.CreatedAt.After(yearlyCutoff) {
			keep[p.ID.String()] = true
			yearlyKept[p.CreatedAt.Year()] = true
		}
	}

	var keepList []catalog.RecoveryPoint
	var deleteList []catalog.RecoveryPoint

	for _, p := range sorted {
		if keep[p.ID.String()] {
			keepList = append(keepList, p)
		} else {
			deleteList = append(deleteList, p)
		}
	}

	keepIDs := make([]string, 0, len(keepList))
	for _, k := range keepList {
		keepIDs = append(keepIDs, k.ID.String())
	}

	deleteIDs := make([]string, 0, len(deleteList))
	for _, d := range deleteList {
		deleteIDs = append(deleteIDs, d.ID.String())
	}

	return &RetentionResult{
		PolicyID: policy.PolicyID,
		Keep:     keepIDs,
		Delete:   deleteIDs,
		DryRun:   true,
		Total:    len(sorted),
		Kept:     len(keepList),
		Deleted:  len(deleteList),
	}, nil
}

// DryRun executa uma retenção em modo simulação (não exclui nada).
func (r *RetentionEngine) DryRun(policy RetentionPolicy, points []catalog.RecoveryPoint) (*RetentionResult, error) {
	return r.Evaluate(policy, points)
}

// Execute executa a retenção efetivamente (exclui os recovery points marcados).
func (r *RetentionEngine) Execute(policy RetentionPolicy, points []catalog.RecoveryPoint) (*RetentionResult, error) {
	result, err := r.Evaluate(policy, points)
	if err != nil {
		return nil, err
	}

	// Aqui deveria excluir os recovery points do banco e do storage
	// Por enquanto, apenas marca como deletado no resultado
	result.DryRun = false

	return result, nil
}

// GetRetentionPolicy obtém a política de retenção de uma política de backup.
func (r *RetentionEngine) GetRetentionPolicy(policyID string) (*RetentionPolicy, error) {
	// Buscar a política de backup para obter o retention_count
	policies, err := r.store.ListPolicies(context.Background())
	if err != nil {
		return nil, fmt.Errorf("failed to list policies: %w", err)
	}

	for _, p := range policies {
		if p.ID.String() == policyID {
			return &RetentionPolicy{
				ID:             p.ID.String(),
				PolicyID:       p.ID.String(),
				Name:           p.Name,
				RetentionCount: p.RetentionCnt,
				Enabled:        p.Enabled,
				CreatedAt:      p.CreatedAt,
				UpdatedAt:      p.UpdatedAt,
			}, nil
		}
	}

	return nil, ErrRetentionNotFound
}