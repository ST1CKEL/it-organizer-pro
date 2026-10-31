using System.Net;
using System.Text.Json;
using System.Threading.RateLimiting;

namespace Organizer.Team;

public static class TeamServer
{
    public static WebApplication Build(string[] args, TimeProvider? clock = null)
    {
        var builder = WebApplication.CreateBuilder(args);
        var urls = builder.Configuration["urls"] ?? "http://127.0.0.1:48721";
        foreach (var url in urls.Split(';', StringSplitOptions.RemoveEmptyEntries))
        {
            if (!Uri.TryCreate(url, UriKind.Absolute, out var uri)
                || uri.Scheme is not ("http" or "https") || !string.IsNullOrEmpty(uri.UserInfo)
                || uri.AbsolutePath != "/" || !string.IsNullOrEmpty(uri.Query) || !string.IsNullOrEmpty(uri.Fragment)
                || uri.Scheme == "http" && !(IPAddress.TryParse(uri.Host.Trim('[', ']'), out var ip) && IPAddress.IsLoopback(ip)))
                throw new InvalidOperationException("Dienstadressen erfordern HTTPS; HTTP ist nur an einer Loopback-IP erlaubt.");
        }
        if (urls.Length == 0) throw new InvalidOperationException("Eine Dienstadresse ist erforderlich.");
        // Only these validated bindings are used; Kestrel endpoint configuration must not bypass TLS policy.
        if (builder.Configuration.GetSection("Kestrel:Endpoints").GetChildren().Any())
            throw new InvalidOperationException("Dienstadressen über --urls konfigurieren, nicht über Kestrel:Endpoints.");
        builder.WebHost.UseUrls(urls);
        builder.WebHost.ConfigureKestrel(options =>
        {
            options.Limits.MaxRequestBodySize = 56_000_000;
            options.Limits.MaxConcurrentConnections = 64;
            options.Limits.RequestHeadersTimeout = TimeSpan.FromSeconds(10);
        });
        builder.Logging.AddFilter("Microsoft.AspNetCore", LogLevel.Warning);
        builder.Services.AddRateLimiter(options =>
        {
            options.GlobalLimiter = PartitionedRateLimiter.Create<HttpContext, string>(_ =>
                RateLimitPartition.GetConcurrencyLimiter("service", _ => new ConcurrencyLimiterOptions { PermitLimit = 4, QueueLimit = 0 }));
            options.OnRejected = async (context, cancel) =>
            {
                context.HttpContext.Response.StatusCode = 429;
                await context.HttpContext.Response.WriteAsJsonAsync(new TeamError("BUSY", "Dienst ist ausgelastet. Später erneut versuchen."), TeamJson.Options, cancel);
            };
        });
        builder.Services.ConfigureHttpJsonOptions(options =>
        {
            options.SerializerOptions.UnmappedMemberHandling = TeamJson.Options.UnmappedMemberHandling;
            options.SerializerOptions.MaxDepth = TeamJson.Options.MaxDepth;
            options.SerializerOptions.Converters.Add(TeamJson.Options.Converters[0]);
        });
        // Request body parsing errors must reach the sanitized error handler, without echoing input.
        builder.Services.Configure<RouteHandlerOptions>(options => options.ThrowOnBadRequest = true);
        builder.Services.AddSingleton(_ => new TeamStore(
            builder.Configuration["data-dir"] ?? Path.Combine(AppContext.BaseDirectory, "team-data"), clock));
        var app = builder.Build();
        // Instantiate and acquire the exclusive storage lock before starting to listen.
        _ = app.Services.GetRequiredService<TeamStore>();
        app.Use(async (context, next) =>
        {
            try { await next(context); }
            catch (OperationCanceledException) when (context.RequestAborted.IsCancellationRequested) { }
            catch (Exception exception)
            {
                // Never log exception input: JSON parser messages may contain submitted values.
                var (status, code, message) = exception switch
                {
                    TeamFailure failure => (failure.Status, failure.Code, failure.Message),
                    BadHttpRequestException bad => (bad.StatusCode, "INVALID_REQUEST", "Anfrageformat oder Anfragegröße ist ungültig."),
                    JsonException => (400, "INVALID_REQUEST", "Anfrageformat ist ungültig."),
                    _ => (500, "SERVICE_ERROR", "Dienstspeicher konnte nicht verarbeitet werden."),
                };
                context.Response.StatusCode = status;
                context.Response.Headers.CacheControl = "no-store";
                await context.Response.WriteAsJsonAsync(new TeamError(code, message), TeamJson.Options, context.RequestAborted);
            }
        });
        app.Use(async (context, next) =>
        {
            context.Response.Headers.CacheControl = "no-store";
            // This service never processes proxy forwarding headers or accepts an insecure remote socket.
            if (!context.Request.IsHttps && context.Connection.RemoteIpAddress is { } ip && !IPAddress.IsLoopback(ip))
                throw new TeamFailure(400, "TLS_REQUIRED", "Außerhalb von Loopback ist TLS erforderlich.");
            await next(context);
        });
        app.UseRateLimiter();
        app.MapGet("/health", () => Results.Json(new { status = "ok", version = "1.2.0" }));
        app.MapPost("/v1/teams", (CreateTeam request, HttpContext context, TeamStore store) =>
        {
            var state = store.Create(request, Bearer(context));
            ETag(context, state.Revision);
            return Results.Json(state, TeamJson.Options, statusCode: 201);
        });
        app.MapGet("/v1/teams/{id:guid}", (Guid id, HttpContext context, TeamStore store) =>
        {
            var state = store.Get(id, Bearer(context));
            ETag(context, state.Revision);
            return Results.Json(state, TeamJson.Options);
        });
        app.MapGet("/v1/teams/{id:guid}/head", (Guid id, HttpContext context, TeamStore store) =>
        {
            var head = store.Head(id, Bearer(context));
            ETag(context, head.Revision);
            return Results.Json(head, TeamJson.Options);
        });
        app.MapPut("/v1/teams/{id:guid}", (Guid id, WriteTeam request, HttpContext context, TeamStore store) =>
            Receipt(context, store.Write(id, Bearer(context), Match(context), request)));
        app.MapPost("/v1/teams/{id:guid}/invitations", (Guid id, InviteMember request, HttpContext context, TeamStore store) =>
            Receipt(context, store.Invite(id, Bearer(context), Match(context), request)));
        app.MapPost("/v1/teams/{id:guid}/invitations/{invitation:guid}/accept", (Guid id, Guid invitation, AcceptInvitation request, HttpContext context, TeamStore store) =>
            Receipt(context, store.Accept(id, invitation, Bearer(context), request)));
        app.MapPost("/v1/teams/{id:guid}/invitations/{invitation:guid}/cancel", (Guid id, Guid invitation, MembershipChange request, HttpContext context, TeamStore store) =>
            Receipt(context, store.CancelInvitation(id, invitation, Bearer(context), Match(context), request)));
        app.MapPost("/v1/teams/{id:guid}/members/{member:guid}/revoke", (Guid id, Guid member, MembershipChange request, HttpContext context, TeamStore store) =>
            Receipt(context, store.Revoke(id, member, Bearer(context), Match(context), request)));
        return app;
    }

    static string Bearer(HttpContext context)
    {
        var values = context.Request.Headers.Authorization;
        if (values.Count != 1 || values[0] is not { Length: 71 } value || !value.StartsWith("Bearer ", StringComparison.OrdinalIgnoreCase))
            throw new TeamFailure(401, "ACCESS_DENIED", "Ein Zugriffsschlüssel ist erforderlich.");
        return value[7..];
    }

    static long Match(HttpContext context)
    {
        var values = context.Request.Headers.IfMatch;
        if (values.Count == 0) throw new TeamFailure(428, "REVISION_REQUIRED", "If-Match mit der gelesenen Version ist erforderlich.");
        var value = values.Count == 1 ? values[0]?.Trim() : null;
        if (value is not { Length: >= 3 and <= 21 } || value[0] != '"' || value[^1] != '"'
            || !long.TryParse(value.AsSpan(1, value.Length - 2), System.Globalization.NumberStyles.None,
                System.Globalization.CultureInfo.InvariantCulture, out var revision) || revision < 1
            || value != $"\"{revision.ToString(System.Globalization.CultureInfo.InvariantCulture)}\"")
            throw new TeamFailure(400, "INVALID_REVISION", "Ein einzelnes starkes Versions-ETag ist erforderlich.");
        return revision;
    }
    static void ETag(HttpContext context, long revision) => context.Response.Headers.ETag = $"\"{revision}\"";
    static IResult Receipt(HttpContext context, CommitReceipt receipt)
    {
        ETag(context, receipt.Revision);
        return Results.Json(receipt, TeamJson.Options);
    }
}
