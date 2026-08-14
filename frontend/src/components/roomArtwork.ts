import loungeImage from "../assets/rooms/lounge.webp";

const artworkByRoomName: Record<string, string> = {
  lounge: loungeImage,
};

export function roomArtwork(roomName: string) {
  return artworkByRoomName[roomName.trim().toLowerCase()];
}
