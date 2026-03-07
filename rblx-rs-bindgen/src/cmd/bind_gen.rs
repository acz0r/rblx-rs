pub async fn run() -> anyhow::Result<()> {
    let count: i64 = 10;
    let label: &str = "Score";

    let _block = luau::comptime_parse! {
        local function greet(name: string): string
            return "Hello, " .. name
        end
        print(greet("world"))
    };

    let frag = luau::fragment! {
        for i = 1, ${count} do
            print(${label})
        end
    };

    let _parsed = luau::parse(frag)?;

    Ok(())
}
