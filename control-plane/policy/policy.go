// Package policy implementa a lógica de políticas de backup.
// Gerencia regras de retenção, agendamento e seleção de recursos.
package policy

import (
	"errors"
	"time"

	"github.com/OpenVCP/opendpp/control-plane/catalog"
)

// ErrPolicyNotFound é retornado quando uma política não é encontrada.
var ErrPolicyNotFound = errors.New("policy not found")

// ErrInvalidPolicy é retornado quando uma política é inválida.
var ErrInvalidPolicy = errors.New("invalid policy")

// PolicyEngine gerencia políticas de backup.
type PolicyEngine struct {
	store *catalog.Queries
}

// NewPolicyEngine cria um novo PolicyEngine.
func NewPolicyEngine(store *catalog.Queries) *PolicyEngine {
	return &PolicyEngine{store: store}
}

// ValidatePolicy valida uma política antes de ser salva.
func (p *PolicyEngine) ValidatePolicy(policy catalog.Policy) error {
	if policy.Name == "" {
		return ErrInvalidPolicy
	}
	if policy.TargetType != "instance" && policy.TargetType != "all" {
		return ErrInvalidPolicy
	}
	if policy.Project == "" {
		policy.Project = "default"
	}
	if policy.IntervalMin == 0 && policy.Cron == "" {
		policy.IntervalMin = 1440 // default: 24 horas
	}
	if policy.RetentionCnt == 0 {
		policy.RetentionCnt = 7 // default: 7 dias
	}
	return nil
}

// CanExecute verifica se uma política pode ser executada agora.
func (p *PolicyEngine) CanExecute(policy catalog.Policy) (bool, error) {
	if !policy.Enabled {
		return false, nil
	}
	if policy.Status == "running" {
		return false, nil
	}
	if policy.LastRunAt == nil {
		return true, nil
	}

	now := time.Now()
	if policy.Cron != "" {
		// Para cron, verificar baseado no próximo agendamento
		return true, nil
	}
	if policy.IntervalMin > 0 {
		nextRun := policy.LastRunAt.Add(time.Duration(policy.IntervalMin) * time.Minute)
		return now.After(nextRun), nil
	}

	return true, nil
}

// CalculateRetention calcula quais recovery points devem ser mantidos ou excluídos
// baseado na política de retenção.
func (p *PolicyEngine) CalculateRetention(points []catalog.RecoveryPoint, retentionCount int) (keep []catalog.RecoveryPoint, delete []catalog.RecoveryPoint) {
	if retentionCount <= 0 {
		return points, nil
	}

	if len(points) <= retentionCount {
		return points, nil
	}

	// Ordenar por data de criação (mais recente primeiro)
	sorted := make([]catalog.RecoveryPoint, len(points))
	copy(sorted, points)
	// Já devem vir ordenados do banco, mas garantir
	for i := 0; i < len(sorted); i++ {
		for j := i + 1; j < len(sorted); j++ {
			if sorted[j].CreatedAt.After(sorted[i].CreatedAt) {
				sorted[i], sorted[j] = sorted[j], sorted[i]
			}
		}
	}

	keep = sorted[:retentionCount]
	delete = sorted[retentionCount:]
	return keep, delete
}

// GetEffectiveRetention retorna a retenção efetiva considerando políticas globais.
func (p *PolicyEngine) GetEffectiveRetention(policy catalog.Policy) int {
	if policy.RetentionCnt > 0 {
		return policy.RetentionCnt
	}
	return 7 // default
}

// EvaluatePolicy avalia uma política e retorna se deve ser executada e quantos
// recovery points devem ser mantidos/excluídos.
func (p *PolicyEngine) EvaluatePolicy(policy catalog.Policy, points []catalog.RecoveryPoint) (shouldExecute bool, keep int, deleteCount int, err error) {
	shouldExecute, err = p.CanExecute(policy)
	if err != nil {
		return false, 0, 0, err
	}

	retentionCount := p.GetEffectiveRetention(policy)
	keepPoints, deletePoints := p.CalculateRetention(points, retentionCount)

	return shouldExecute, len(keepPoints), len(deletePoints), nil
}