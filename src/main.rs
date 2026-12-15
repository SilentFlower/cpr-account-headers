//! 启动独立进程，组合账号出站覆写和扩展页管理能力

mod diagnostics;
mod host_json;
mod management;
mod store;

use std::error::Error;

#[cfg(unix)]
use std::{
    io::{stdin, stdout},
    os::fd::AsFd,
};
use tokio::io::{BufReader, BufWriter};
#[cfg(not(unix))]
use tokio::io::{stdin, stdout};
#[cfg(unix)]
use tokio::net::unix::pipe::{Receiver, Sender};

use gateway_plugin_sdk::{
    Manifest, PluginFault,
    client::{OutboundCall, OutboundRequest, PluginBuilder, PluginSession, SessionConfig},
};

/// 连接宿主的标准管道，校验清单后运行插件会话
/// @return 正常关闭或握手、配置、协议错误
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    // 宿主通过匿名管道发送 RPC。用事件循环处理就绪通知，避免每次短读写都切换阻塞线程
    #[cfg(unix)]
    let (input, output) = (
        Receiver::from_owned_fd(stdin().as_fd().try_clone_to_owned()?)?,
        Sender::from_owned_fd(stdout().as_fd().try_clone_to_owned()?)?,
    );
    #[cfg(not(unix))]
    let (input, output) = (stdin(), stdout());
    // 合并同一帧的短读写，帧边界仍由 SDK 主动刷新，避免等待下一次调用
    let session = PluginSession::accept(
        BufReader::with_capacity(16 * 1024, input),
        BufWriter::new(output),
        SessionConfig::default(),
    )
    .await?;
    let manifest = Manifest::from_author_slice(include_bytes!("../plugin.json"))?;
    if session.handshake().plugin_id != manifest.plugin_id()?
        || session.handshake().contributes != manifest.contributes
    {
        return Err("插件握手身份不匹配".into());
    }
    let tests = diagnostics::Diagnostics::default();
    let outbound_tests = tests.clone();
    let plugin = PluginBuilder::from_manifest(manifest)?
        .middleware(move |call| outbound(call, outbound_tests.clone()))?
        .management(management::registration(), move |call| {
            management::handle(call, tests.clone())
        })?
        .build()?;
    session.run(plugin).await?;
    Ok(())
}

/// 按实际选中账号读取规则，在准备链返回后覆写头部
/// @param call 宿主冻结归属的上游准备调用
/// @param tests 当前进程的测试关联与诊断记录
/// @return 正文与目标保持原样的准备请求
async fn outbound(
    call: OutboundCall,
    tests: diagnostics::Diagnostics,
) -> Result<OutboundRequest, PluginFault> {
    let test = tests.target(&call.metadata, &call.request.body)?;
    let snapshot = store::load(&call.host, call.metadata.account_id.clone())
        .await
        .map_err(|error| PluginFault::new(error.code, "Account header rules are unavailable."))?;
    let mut request = call.next.run(call.request).await?;
    let before = test.as_ref().map(|_| request.head.headers.clone());
    snapshot.rule.apply(&mut request.head.headers);
    if let (Some(id), Some(before)) = (test, before) {
        tests.record(
            &id,
            &call.metadata,
            &request.head.target,
            &snapshot.rule,
            &before,
            &request.head.headers,
        );
    }
    Ok(request)
}
