using System.IO;

namespace FFmpegUI.Conversion
{
    /// <summary>
    /// Puts a converted file in the place of its original.
    /// </summary>
    public static class OriginalReplacer
    {
        /// <returns>Where the converted file is now.</returns>
        public static string Replace(string original, string converted)
        {
            var replacement = Path.ChangeExtension(original, Path.GetExtension(converted));

            if (string.Equals(replacement, original, StringComparison.OrdinalIgnoreCase))
            {
                File.Move(converted, original, overwrite: true);
                return original;
            }

            // The name with the new extension can belong to another file, which must survive.
            if (File.Exists(replacement))
                replacement = converted;
            else
                File.Move(converted, replacement);

            File.Delete(original);
            return replacement;
        }
    }
}
