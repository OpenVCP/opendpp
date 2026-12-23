import { Button, Space, Result } from 'antd'

export function NotFound() {
  return (
    <div style={{ display: 'flex', height: '100vh', alignItems: 'center', justifyContent: 'center', background: 'var(--ovcp-bg)' }}>
      <Result
        status="404"
        title="404 Not Found"
        subTitle="Sorry, the page you visited does not exist."
        extra={
          <Space>
            <Button
              type="primary"
              onClick={() => {
                window.location.href = '/'
              }}
            >
              Back Home
            </Button>
          </Space>
        }
      />
    </div>
  )
}
