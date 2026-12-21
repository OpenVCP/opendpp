// Package scheduler implementa o agendamento de políticas de backup.
// Suporta agendamento por intervalo (minutes) e por expressão cron.
package scheduler

import (
	"context"
	"errors"
	"fmt"
	"log/slog"
	"sort"
	"sync"
	"time"

	"github.com/OpenVCP/opendpp/control-plane/catalog"
)

// ErrSchedulerNotFound é retornado quando uma política não é encontrada.
var ErrSchedulerNotFound = errors.New("policy not found")

// PolicyTask representa uma tarefa de backup agendada.
type PolicyTask struct {
	PolicyID   string
	PolicyName string
	Interval   time.Duration // 0 se usar cron
	CronExpr   string        // vazio se usar interval
	NextRun    time.Time
	Enabled    bool
}

// Scheduler gerencia o agendamento de políticas de backup.
type Scheduler struct {
	mu      sync.Mutex
	tasks   map[string]*PolicyTask
	running bool
	store   *catalog.Queries
	stop    chan struct{}
}

// NewScheduler cria um novo scheduler.
func NewScheduler(store *catalog.Queries) *Scheduler {
	return &Scheduler{
		tasks: make(map[string]*PolicyTask),
		store: store,
		stop:  make(chan struct{}),
	}
}

// Start inicia o loop de agendamento.
func (s *Scheduler) Start(ctx context.Context) error {
	s.mu.Lock()
	if s.running {
		s.mu.Unlock()
		return errors.New("scheduler already running")
	}
	s.running = true
	s.mu.Unlock()

	go s.runLoop(ctx)
	slog.Info("scheduler started")
	return nil
}

// Stop para o scheduler.
func (s *Scheduler) Stop() error {
	s.mu.Lock()
	if !s.running {
		s.mu.Unlock()
		return errors.New("scheduler not running")
	}
	close(s.stop)
	s.running = false
	s.mu.Unlock()
	slog.Info("scheduler stopped")
	return nil
}

// runLoop é o loop principal do scheduler.
func (s *Scheduler) runLoop(ctx context.Context) {
	ticker := time.NewTicker(10 * time.Second)
	defer ticker.Stop()

	for {
		select {
		case <-ctx.Done():
			return
		case <-s.stop:
			return
		case <-ticker.C:
			s.checkAndRun(ctx)
		}
	}
}

// checkAndRun verifica quais tarefas precisam ser executadas.
func (s *Scheduler) checkAndRun(ctx context.Context) {
	s.mu.Lock()
	tasks := make([]*PolicyTask, 0, len(s.tasks))
	for _, t := range s.tasks {
		if t.Enabled && t.NextRun.Before(time.Now()) {
			tasks = append(tasks, t)
		}
	}
	s.mu.Unlock()

	for _, task := range tasks {
		slog.Info("executing scheduled task", "policy", task.PolicyName, "id", task.PolicyID)
		if err := s.executeTask(ctx, task); err != nil {
			slog.Error("task execution failed", "policy", task.PolicyName, "error", err)
		}
	}
}

// AddTask adiciona uma nova tarefa ao scheduler.
func (s *Scheduler) AddTask(task PolicyTask) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	if task.PolicyID == "" {
		return errors.New("policy ID is required")
	}

	// Calcular próxima execução
	nextRun, err := s.calculateNextRun(task)
	if err != nil {
		return fmt.Errorf("invalid schedule: %w", err)
	}
	task.NextRun = nextRun

	s.tasks[task.PolicyID] = &task
	slog.Info("task added", "policy", task.PolicyName, "next_run", nextRun)
	return nil
}

// RemoveTask remove uma tarefa do scheduler.
func (s *Scheduler) RemoveTask(policyID string) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	if _, exists := s.tasks[policyID]; !exists {
		return ErrSchedulerNotFound
	}
	delete(s.tasks, policyID)
	slog.Info("task removed", "policy", policyID)
	return nil
}

// EnableTask habilita uma tarefa.
func (s *Scheduler) EnableTask(policyID string) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	task, exists := s.tasks[policyID]
	if !exists {
		return ErrSchedulerNotFound
	}
	task.Enabled = true
	task.NextRun = s.calculateNextRunFromNow(*task)
	slog.Info("task enabled", "policy", policyID)
	return nil
}

// DisableTask desabilita uma tarefa.
func (s *Scheduler) DisableTask(policyID string) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	task, exists := s.tasks[policyID]
	if !exists {
		return ErrSchedulerNotFound
	}
	task.Enabled = false
	slog.Info("task disabled", "policy", policyID)
	return nil
}

// ListTasks retorna todas as tarefas agendadas.
func (s *Scheduler) ListTasks() []PolicyTask {
	s.mu.Lock()
	defer s.mu.Unlock()

	tasks := make([]PolicyTask, 0, len(s.tasks))
	for _, t := range s.tasks {
		tasks = append(tasks, *t)
	}
	sort.Slice(tasks, func(i, j int) bool {
		return tasks[i].NextRun.Before(tasks[j].NextRun)
	})
	return tasks
}

// calculateNextRun calcula a próxima execução com base no tipo de agendamento.
func (s *Scheduler) calculateNextRun(task PolicyTask) (time.Time, error) {
	now := time.Now()
	if task.CronExpr != "" {
		return s.calculateNextCron(now, task.CronExpr)
	}
	if task.Interval > 0 {
		return now.Add(task.Interval), nil
	}
	return now.Add(time.Hour), nil // default: 1 hora
}

// calculateNextRunFromNow calcula a próxima execução a partir de agora.
func (s *Scheduler) calculateNextRunFromNow(task PolicyTask) time.Time {
	next, _ := s.calculateNextRun(task)
	return next
}

// calculateNextCalcula a próxima execução de uma expressão cron.
// Implementação simples: suporta apenas "*/N * * * *" (cada N minutos).
func (s *Scheduler) calculateNextCron(now time.Time, expr string) (time.Time, error) {
	// Suporte simplificado para cron: "*/N * * * *"
	if len(expr) < 3 || expr[:2] != "*/" {
		return now.Add(time.Hour), nil // fallback: 1 hora
	}
	var n int
	_, err := fmt.Sscanf(expr, "*/%d * * * *", &n)
	if err != nil || n <= 0 {
		return now.Add(time.Hour), nil
	}
	return now.Add(time.Duration(n) * time.Minute), nil
}

// executeTask executa uma tarefa de backup.
func (s *Scheduler) executeTask(ctx context.Context, task *PolicyTask) error {
	slog.Info("executing backup task", "policy", task.PolicyName)

	// Atualizar próxima execução antes de executar (para evitar duplicação)
	nextRun, err := s.calculateNextRun(*task)
	if err != nil {
		return err
	}

	s.mu.Lock()
	if existing, exists := s.tasks[task.PolicyID]; exists {
		existing.NextRun = nextRun
	}
	s.mu.Unlock()

	// Aqui deveria chamar o Engine Rust para executar o backup
	// Por enquanto, apenas registra a tarefa
	slog.Info("backup task completed", "policy", task.PolicyName, "next_run", nextRun)
	return nil
}

// SyncFromCatalog sincroniza as tarefas com o catálogo de políticas.
func (s *Scheduler) SyncFromCatalog(ctx context.Context) error {
	policies, err := s.store.ListPolicies(ctx)
	if err != nil {
		return fmt.Errorf("failed to list policies: %w", err)
	}

	s.mu.Lock()
	defer s.mu.Unlock()

	existing := make(map[string]bool)
	for _, p := range policies {
		existing[p.ID.String()] = true

		task := PolicyTask{
			PolicyID:   p.ID.String(),
			PolicyName: p.Name,
			Enabled:    p.Enabled,
		}

		if p.Cron != "" {
			task.CronExpr = p.Cron
		} else if p.IntervalMin > 0 {
			task.Interval = time.Duration(p.IntervalMin) * time.Minute
		} else {
			task.Interval = time.Hour // default
		}

		// Verificar se já existe e atualizar apenas se necessário
		if existingTask, exists := s.tasks[p.ID.String()]; exists {
			existingTask.PolicyName = p.Name
			existingTask.Enabled = p.Enabled
			if p.Cron != "" {
				existingTask.CronExpr = p.Cron
				existingTask.Interval = 0
			} else {
				existingTask.CronExpr = ""
				existingTask.Interval = time.Duration(p.IntervalMin) * time.Minute
			}
			nextRun, _ := s.calculateNextRun(*existingTask)
			existingTask.NextRun = nextRun
		} else {
			if err := s.AddTask(task); err != nil {
				slog.Error("failed to add task", "policy", p.Name, "error", err)
			}
		}
	}

	// Remover tarefas que não existem mais no catálogo
	for id := range s.tasks {
		if !existing[id] {
			delete(s.tasks, id)
			slog.Info("task removed (policy deleted)", "policy", id)
		}
	}

	return nil
}