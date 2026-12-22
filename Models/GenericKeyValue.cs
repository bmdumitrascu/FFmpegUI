namespace FFmpegUI.Models
{
    public class GenericKeyValue
    {
        public string Key { get; set; }
        public string Value { get; set; }

        public GenericKeyValue(string key, string value)
        {
            this.Key = key;
            this.Value = value;
        }
    }
}
