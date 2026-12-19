using AgrusScanner.Services;
using Xunit;

namespace AgrusScanner.Tests;

// A feed that needs a newer app must be reported to the user, never skipped silently or downloaded.
public class SignatureUpdaterTests
{
    [Theory]
    [InlineData("1.0.13", "1.0.12", "1.0.13")]
    [InlineData("v1.1.0", "1.0.12", "1.1.0")]
    [InlineData("1.0.12", "1.0.12", null)]
    [InlineData("1.0.5", "1.0.12", null)]
    [InlineData("", "1.0.12", null)]
    [InlineData(null, "1.0.12", null)]
    public void RequiredAppVersion_IsSetOnlyWhenFeedNeedsNewerApp(string? minApp, string app, string? expected)
    {
        Assert.Equal(expected, SignatureUpdater.RequiredAppVersion(minApp, Version.Parse(app)));
    }

    [Fact]
    public async Task DownloadAndInstall_RefusesPackageThatNeedsNewerApp()
    {
        var info = new SignatureUpdateInfo("2026.12.19.1", "", "", RequiresAppVersion: "9.9.9");
        var (ok, error) = await SignatureUpdater.DownloadAndInstallAsync(info);
        Assert.False(ok);
        Assert.Contains("9.9.9", error);
    }
}
