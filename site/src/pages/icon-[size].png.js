import sharp from "sharp";
export const getStaticPaths = () => ["180", "192", "512"].map(size => ({ params: { size } }));
export const GET = async ({ params }) => new Response(await sharp("src/img/symbol.svg", { density: 144 }).resize(+params.size).png().toBuffer());
