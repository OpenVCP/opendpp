package engine_runner

import (
	"testing"
)

func TestEngineAvailable(t *testing.T) {
	// Este teste verifica se o engine Rust está disponível.
	// Em CI, o engine deve estar instalado no PATH.
	available := EngineAvailable()
	if !available {
		t.Skip("openvcp-engine não está instalado neste ambiente")
	}
}

func TestRunEngineNotFound(t *testing.T) {
	// Testar com comando inexistente
	result, err := RunEngine([]string{"nonexistent-command"})
	if err == nil {
		t.Error("esperava erro para comando inexistente")
	}
	if result.Success {
		t.Error("não deveria ter sucesso para comando inexistente")
	}
	if result.ExitCode == 0 {
		t.Error("exit code não deveria ser 0 para comando inexistente")
	}
}