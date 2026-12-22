namespace FFmpegUI.WinUI.Conversion
{
    public sealed record LoudnessMeasurements(double IntegratedLoudness, double SamplePeak)
    {
        private const double TargetIntegratedLoudness = -23.0;
        private const double TargetSamplePeak = -1.5;

        /// <summary>
        /// The gain that reaches the target loudness without pushing the peak over its limit.
        /// </summary>
        public double GainDb => Math.Min(
            TargetIntegratedLoudness - IntegratedLoudness,
            TargetSamplePeak - SamplePeak);
    }
}
