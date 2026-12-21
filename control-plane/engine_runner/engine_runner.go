// Package engine_runner integra o Manager Go com o Engine Rust.
// Chama o binário openvcp-engine para processar backups via subprocess.
package engine_runner

import (
	"bytes"
	"os/exec"
)

// EngineResult contém o resultado de uma execução do engine Rust.
type EngineResult struct {
	Success    bool
	Stdout     string
	Stderr     string
	ExitCode   int
}

// RunEngine executa o openvcp-engine com os argumentos fornecidos.
func RunEngine(args []string) (*EngineResult, error) {
	cmd := exec.Command("openvcp-engine", args...)
	var stdout, stderr bytes.Buffer
	cmd.Stdout = &stdout
	cmd.Stderr = &stderr

	err := cmd.Run()
	exitCode := -1
	if err != nil {
		if exitErr, ok := err.(*exec.ExitError); ok {
			exitCode = exitErr.ExitCode()
		}
	}

	return &EngineResult{
		Success:  err == nil,
		Stdout:   stdout.String(),
		Stderr:   stderr.String(),
		ExitCode: exitCode,
	}, err
}

// ProcessBackup processa um backup através do engine Rust.
func ProcessBackup(inputFile, outputDir string) (*EngineResult, error) {
	return RunEngine([]string{"process", inputFile, outputDir})
}

// EngineAvailable verifica se o engine Rust está disponível.
func EngineAvailable() bool {
	result, err := RunEngine([]string{"preflight"})
	if err != nil {
		return false
	}
	return result.Success
}