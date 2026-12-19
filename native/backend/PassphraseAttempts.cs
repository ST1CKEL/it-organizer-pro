namespace Organizer;

// Local UI/RPC pacing only. A copy of the file is protected by the KDF, not this timer.
internal sealed class PassphraseAttempts
{
    readonly Lock gate = new();
    int failures;
    long retryAt;

    public T Verify<T>(Func<T> verify)
    {
        lock (gate)
        {
            var remaining = retryAt - Environment.TickCount64;
            if (remaining > 0)
                throw new InvalidOperationException($"Zu viele Fehlversuche. In {(remaining + 999) / 1000} s erneut versuchen.");
            try
            {
                var result = verify();
                failures = 0;
                return result;
            }
            catch (InvalidDataException ex) when (ex.Message == CryptoStore.AuthenticationError)
            {
                failures = Math.Min(8, failures + 1);
                if (failures >= 3)
                    retryAt = Environment.TickCount64 + Math.Min(60, 2 << (failures - 3)) * 1000;
                throw;
            }
        }
    }
}
